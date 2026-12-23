//! The hub's part of unchanged chunks (`lan::chunk_ref`, arismoko/horizon#26733): what of a
//! player's batch goes as a reference, and a client that lost one.

use std::{ops::Range, sync::Arc};

use horizon_protocol::{buf::varint_size, chunk_ref::Message, ids::play::clientbound as ids};

use super::{Body, Hub};
use crate::{chunk::Chunk, lan::chunk_ref::Holds, section_mask::SectionMask, world::World};

type Protos<'a> = &'a dyn Fn(i32, i32) -> Option<SectionMask>;

/// References a player is sent in one tick at most, and how many it may not yet have taken: a
/// client reads each from its disk, and no more than this wait in its queues.
const REFS_PER_TICK: u32 = 64;
const REFS_IN_FLIGHT: u32 = 256;

/// The references the next tick may carry.
pub(super) fn reference_budget(in_flight: u32) -> usize {
    REFS_PER_TICK.min(REFS_IN_FLIGHT.saturating_sub(in_flight)) as usize
}

/// What follows a run of `count` references.
pub(super) fn sync(count: u32) -> Vec<u8> {
    crate::lan::chunk_ref::payload(&Message::Sync(count))
}

impl Hub {
    /// What the player's client holds, when it may be sent references: not under anti-xray
    /// rules, which make a body of its own, nor while a mod rules on chunk packets.
    pub(super) fn chunk_holds(&self, i: usize) -> Option<Arc<Holds>> {
        let g = &self.guests[i];
        let holds = g.sender.chunk_holds.as_ref()?;
        let ruled = crate::lan::outgoing_watch::any()
            && crate::lan::outgoing_watch::watched_body(&[ids::LEVEL_CHUNK_WITH_LIGHT as u8]);
        (!ruled && self.terrain_rules(g.conn).is_none()).then(|| holds.clone())
    }

    /// Whether the column would go as a reference.
    pub(super) fn holds_reference(
        &self,
        chunk: &Chunk,
        world: &World,
        protos: Protos,
        holds: &Holds,
    ) -> bool {
        let around = self.encoder.around(chunk, world, protos);
        self.lan
            .shared
            .chunk_refs
            .has_reference(&self.config.dimension, chunk, around, holds)
    }

    /// The reference in place of a column the client holds as it is now.
    pub(super) fn chunk_reference(
        &self,
        chunk: &Chunk,
        world: &World,
        protos: Protos,
        holds: &Holds,
    ) -> Option<Vec<u8>> {
        let around = self.encoder.around(chunk, world, protos);
        self.lan.shared.chunk_refs.reference(
            &self.config.dimension,
            &self.encoder,
            chunk,
            world,
            around,
            holds,
        )
    }

    /// The hash of `body`, the column's packet as encoded now, id included.
    pub(super) fn chunk_hash(
        &self,
        chunk: &Chunk,
        world: &World,
        protos: Protos,
        body: &[u8],
    ) -> Option<(u64, Range<usize>)> {
        let payload = body.get(varint_size(ids::LEVEL_CHUNK_WITH_LIGHT)..)?;
        let around = self.encoder.around(chunk, world, protos);
        self.lan.shared.chunk_refs.hash(
            &self.config.dimension,
            &self.encoder,
            chunk,
            around,
            payload,
        )
    }

    /// Each body of a player's batch with what goes before it: a column sent in full is tagged
    /// with its hash, or becomes a reference when the client turns out to hold it.
    pub(super) fn tag_chunks(
        &self,
        i: usize,
        batch: Vec<Body>,
        chunks: &[&Chunk],
        hashes: &[Option<(u64, Range<usize>)>],
        world: &World,
        protos: Protos,
    ) -> Vec<(Option<Vec<u8>>, Body)> {
        let holds = self.chunk_holds(i);
        batch
            .into_iter()
            .map(|body| {
                let (Some(holds), Body::Level(j)) = (holds.as_deref(), &body) else {
                    return (None, body);
                };
                let Some(hash) = hashes[*j].clone() else {
                    return (None, body);
                };
                let chunk = chunks[*j];
                if crate::lan::chunk_ref::Server::holds(holds, hash.0)
                    && let Some(reference) = self.chunk_reference(chunk, world, protos, holds)
                {
                    return (None, Body::Saved(reference.into()));
                }
                let tag = self.lan.shared.chunk_refs.store(chunk, holds, hash);
                (Some(tag), body)
            })
            .collect()
    }

    /// What the client says of the references: it has taken some, or could not use one, whose
    /// column is then sent again, first.
    pub(super) fn chunk_message(&mut self, i: usize, data: &[u8]) {
        let miss = match horizon_protocol::chunk_ref::decode(data) {
            Ok(Message::Miss(miss)) => miss,
            Ok(Message::Sync(count)) => {
                self.guests.update(i, |g| {
                    g.refs_in_flight = g.refs_in_flight.saturating_sub(count);
                });
                return;
            }
            _ => return,
        };
        let Some(holds) = self.guests[i].sender.chunk_holds.clone() else {
            return;
        };
        crate::lan::chunk_ref::Server::lost(&holds, miss.hash);
        let key = (miss.x, miss.z);
        self.guests.update(i, |g| {
            // Only what was sent, so that a client cannot queue a column twice.
            if g.sent_chunks.remove(&key) {
                g.chunk_queue.insert(0, key);
            }
        });
    }
}
