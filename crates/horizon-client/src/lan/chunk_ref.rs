//! The server's side of unchanged chunks (`horizon_protocol::chunk_ref`, arismoko/horizon#26733):
//! the hash of what each column's chunk packet says, and what each player holds.
//!
//! A hash is over the packet body without its block entity list, which a reference carries
//! again, so a block entity's tag never goes stale. Everything else in the body (blocks, biomes,
//! light, heightmaps) comes from the column's sections and from which of its neighbours' sections
//! have blocks. Sections are immutable behind `Arc` (an edit moves a section, `chunks::Encoded`),
//! so a hash holds while the column has the same sections and the same neighbour mask: it is
//! computed once per version and shared by every player, and nothing has to invalidate it.

use std::sync::{Arc, Mutex, OnceLock, Weak, atomic::Ordering};

use horizon_protocol::{
    buf::{Codec, List, Writer},
    chunk::BlockEntityInfo,
    chunk_ref::{self, Message},
    packets::{configuration::CustomPayload, play},
};
use xxhash_rust::xxh3::{Xxh3, xxh3_64_with_seed};

use super::{chunk_cache::stats, chunks::ChunkEncoder};
use crate::{
    chunk::{Chunk, Section},
    fast_hash::{FxHashMap, FxHashSet},
    section_mask::SectionMask,
    world::World,
};

/// Hashes a player holds that the server remembers: what the client answered with, and what it
/// was sent since. Past this, later chunks are sent in full again.
const MAX_HOLDS: usize = 1 << 16;
/// Entries stored between sweeps of those whose column is gone.
const SWEEP: usize = 4096;

/// The chunk hashes a player's client holds.
pub struct Holds(Mutex<FxHashSet<u64>>);

impl Holds {
    fn has(&self, hash: u64) -> bool {
        self.0.lock().unwrap().contains(&hash)
    }
    fn add(&self, hash: u64) {
        let mut held = self.0.lock().unwrap();
        if held.len() < MAX_HOLDS {
            held.insert(hash);
        }
    }
    fn remove(&self, hash: u64) {
        self.0.lock().unwrap().remove(&hash);
    }
}

/// A connection's `horizon:chunk_cache` answer in configuration.
#[derive(Default)]
pub struct Capability {
    asked: bool,
    held: Option<Vec<u64>>,
}

impl Capability {
    /// The query for a server's `world`, marking it asked.
    pub fn query(&mut self, world: u64) -> CustomPayload {
        self.asked = true;
        CustomPayload {
            channel: chunk_ref::CHANNEL.into(),
            data: chunk_ref::query(world),
        }
    }
    pub fn receive(&mut self, data: &[u8]) -> Result<(), String> {
        if !self.asked || self.held.is_some() {
            return Err("chunk cache: an answer nobody asked for".into());
        }
        self.held = Some(chunk_ref::read_answer(data).map_err(|e| e.to_string())?);
        Ok(())
    }
    /// What the player holds; none for a client that did not answer.
    pub fn holds(&self) -> Option<Arc<Holds>> {
        let held = self.held.as_ref()?;
        Some(Arc::new(Holds(Mutex::new(held.iter().copied().collect()))))
    }
}

/// What a column's chunk packet says, while its sections and neighbour mask are the same.
struct Entry {
    sections: Vec<Weak<Section>>,
    around: SectionMask,
    hash: u64,
    /// Where the block entity list starts in the body, and the bytes after it (the light).
    tags_at: usize,
    after_tags: usize,
    /// The section, cell and state of each block that may have a block entity.
    candidates: Arc<[(u16, u16, u32)]>,
}

impl Entry {
    fn is_of(&self, chunk: &Chunk, around: SectionMask) -> bool {
        self.around == around
            && self.sections.len() == chunk.sections.len()
            && self
                .sections
                .iter()
                .zip(&chunk.sections)
                .all(|(w, s)| std::ptr::eq(w.as_ptr(), Arc::as_ptr(s)))
    }
}

#[derive(Default)]
struct Hashes {
    levels: FxHashMap<String, FxHashMap<(i32, i32), Entry>>,
    stored: usize,
}

/// The server's: shared by every hub and player.
#[derive(Default)]
pub struct Server {
    /// What names the world to clients, and the hashes' key, both from the seed.
    world: OnceLock<(u64, u64)>,
    hashes: Mutex<Hashes>,
}

impl Server {
    pub fn set_seed(&self, seed: i64) {
        let seed = seed.to_le_bytes();
        let _ = self.world.set((
            xxh3_64_with_seed(&seed, 1),
            xxh3_64_with_seed(&seed, 2),
        ));
    }

    /// What names the world in the query.
    pub fn world(&self) -> Option<u64> {
        self.world.get().map(|w| w.0)
    }

    /// The column's hash and where its tags are, computed from `body`, its packet's payload as
    /// `encoder` wrote it now, unless it is known. None for a body that cannot be read.
    pub(super) fn hash(
        &self,
        level: &str,
        encoder: &ChunkEncoder,
        chunk: &Chunk,
        around: SectionMask,
        body: &[u8],
    ) -> Option<(u64, std::ops::Range<usize>)> {
        let mut hashes = self.hashes.lock().unwrap();
        if let Some(e) = hashes
            .levels
            .get(level)
            .and_then(|l| l.get(&(chunk.x, chunk.z)))
            .filter(|e| e.is_of(chunk, around))
        {
            return Some((e.hash, e.tags_at..body.len().checked_sub(e.after_tags)?));
        }
        let started = std::time::Instant::now();
        let tags = chunk_ref::tags_range(body).ok()?;
        let mut hasher = Xxh3::with_seed(self.world.get()?.1);
        hasher.update(&body[..tags.start]);
        hasher.update(&body[tags.end..]);
        let hash = hasher.digest();
        let entry = Entry {
            sections: chunk.sections.iter().map(Arc::downgrade).collect(),
            around,
            hash,
            tags_at: tags.start,
            after_tags: body.len() - tags.end,
            candidates: encoder.entity_candidates(chunk).into(),
        };
        stats().ref_hashes.fetch_add(1, Ordering::Relaxed);
        stats()
            .ref_hash_ns
            .fetch_add(started.elapsed().as_nanos() as u64, Ordering::Relaxed);
        hashes.stored += 1;
        if hashes.stored.is_multiple_of(SWEEP) {
            for level in hashes.levels.values_mut() {
                level.retain(|_, e| e.sections.iter().all(|w| w.strong_count() > 0));
            }
        }
        hashes
            .levels
            .entry(level.to_owned())
            .or_default()
            .insert((chunk.x, chunk.z), entry);
        Some((hash, tags))
    }

    /// The reference to send for a column `holds` has, without encoding it: none when its hash is
    /// not known or the client does not hold it.
    pub(super) fn reference(
        &self,
        level: &str,
        encoder: &ChunkEncoder,
        chunk: &Chunk,
        world: &World,
        around: SectionMask,
        holds: &Holds,
    ) -> Option<Vec<u8>> {
        let (hash, candidates) = {
            let hashes = self.hashes.lock().unwrap();
            let e = hashes.levels.get(level)?.get(&(chunk.x, chunk.z))?;
            if !e.is_of(chunk, around) || !holds.has(e.hash) {
                return None;
            }
            (e.hash, e.candidates.clone())
        };
        let mut entities: Vec<BlockEntityInfo> = candidates
            .iter()
            .filter_map(|&(section, cell, state)| {
                encoder.chunk_entity_info(
                    chunk,
                    &world.block_entities,
                    usize::from(section),
                    cell,
                    state,
                )
            })
            .collect();
        ChunkEncoder::order_chunk_entities(chunk, &mut entities);
        let mut tags = Writer::new();
        List::<BlockEntityInfo>::write(&entities, &mut tags);
        (tags.data.len() <= chunk_ref::MAX_TAGS).then(|| {
            stats().references.fetch_add(1, Ordering::Relaxed);
            payload(&Message::Reference(
                chunk_ref::Chunk {
                    x: chunk.x,
                    z: chunk.z,
                    hash,
                },
                tags.data,
            ))
        })
    }

    /// What goes before a full chunk, and records that the client now holds it.
    pub(super) fn store(
        &self,
        chunk: &Chunk,
        holds: &Holds,
        (hash, tags): (u64, std::ops::Range<usize>),
    ) -> Vec<u8> {
        holds.add(hash);
        payload(&Message::Store(
            chunk_ref::Chunk {
                x: chunk.x,
                z: chunk.z,
                hash,
            },
            tags,
        ))
    }

    /// The client has `hash`.
    pub(super) fn holds(holds: &Holds, hash: u64) -> bool {
        holds.has(hash)
    }

    /// The client's entry was gone.
    pub(super) fn lost(holds: &Holds, hash: u64) {
        holds.remove(hash);
    }
}

fn payload(message: &Message) -> Vec<u8> {
    play::Clientbound::CustomPayload(CustomPayload {
        channel: chunk_ref::CHANNEL.into(),
        data: chunk_ref::encode(message),
    })
    .encode()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunk::Light;
    use horizon_protocol::registry::Builtin;

    #[test]
    fn a_hash_holds_until_what_the_packet_says_changes() {
        let states = [("minecraft:air", false), ("minecraft:stone", false)]
            .map(|(n, fluid)| (Arc::<str>::from(n), fluid));
        let biomes = ["a".to_owned(), "b".to_owned()];
        let encoder = ChunkEncoder::new(states, &Builtin::default(), &biomes, &biomes);
        let server = Server::default();
        server.set_seed(5);
        let world = World::new(horizon_world::registry::BlockStateId(0), 0);
        let mut chunk = Chunk::empty(2, -7);
        chunk.set(1, 4, 1, 1);
        let holds = Holds(Mutex::default());
        // Every neighbour has blocks: every light layer is in the packet.
        let around = SectionMask::ALL;
        // The hash of the column as it is, after which the client holds it.
        let sent = |chunk: &Chunk, around| {
            let body = encoder.body_with(chunk, &world, &|_, _| Some(SectionMask::ALL));
            let (hash, tags) = server
                .hash("minecraft:overworld", &encoder, chunk, around, &body[1..])
                .unwrap();
            holds.add(hash);
            assert!(tags.end <= body.len() - 1);
            hash
        };
        let unchanged = |chunk: &Chunk, around| {
            server
                .reference("minecraft:overworld", &encoder, chunk, &world, around, &holds)
                .is_some()
        };
        let mut hash = sent(&chunk, around);
        assert!(unchanged(&chunk, around));
        // Which neighbours have blocks decides which light layers the packet has.
        assert!(!unchanged(&chunk, SectionMask::EMPTY));
        type Edit = fn(&mut Chunk);
        let edits: [(&str, Edit); 3] = [
            ("a block", |c| {
                c.set(3, 4, 3, 1);
            }),
            ("light alone", |c| {
                Arc::make_mut(&mut c.sections[4]).light = Light::Uniform(0x3A);
            }),
            ("a biome alone", |c| {
                Arc::make_mut(&mut c.sections[2]).biomes.set(0, 1);
            }),
        ];
        for (what, edit) in edits {
            edit(&mut chunk);
            assert!(!unchanged(&chunk, around), "{what}");
            let next = sent(&chunk, around);
            assert_ne!(next, hash, "{what}");
            assert!(unchanged(&chunk, around), "{what}");
            hash = next;
        }
    }

    #[test]
    fn an_answer_is_taken_once_and_only_when_asked() {
        let answer = chunk_ref::answer(&[4, 5]);
        let mut capability = Capability::default();
        assert!(capability.receive(&answer).is_err(), "unasked");
        capability.query(1);
        assert!(capability.holds().is_none(), "no answer, no references");
        capability.receive(&answer).unwrap();
        assert!(capability.receive(&answer).is_err(), "twice");
        let holds = capability.holds().unwrap();
        assert!(holds.has(4) && !holds.has(6));
    }
}
