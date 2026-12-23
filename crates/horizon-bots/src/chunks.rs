//! `--chunk-cache DIR`: a Horizon client that keeps the chunks it was sent
//! (`horizon_protocol::chunk_ref`), so that a later run of the bots is sent references for them.

use std::{collections::HashMap, fs, io, ops::Range, path::PathBuf, sync::Mutex};

use horizon_protocol::{
    chunk_ref::{self, Message},
    packets::configuration as cfg,
};

pub struct Cache {
    dir: PathBuf,
    tag: Mutex<Option<(chunk_ref::Chunk, Range<usize>)>>,
    /// Chunks kept this run, written at its end so that writing them does not slow its reading
    /// (the client writes on a thread of its own).
    kept: Mutex<HashMap<u64, Vec<u8>>>,
}

/// What a `horizon:chunk_cache` play message asks of the bot.
pub enum Play {
    Nothing,
    /// The chunk packet's payload a reference stands for.
    Chunk(Vec<u8>),
    /// The answer to a reference to a chunk that isn't held.
    Miss(cfg::CustomPayload),
}

impl Cache {
    pub fn new(dir: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&dir)?;
        Ok(Self {
            dir,
            tag: Mutex::default(),
            kept: Mutex::default(),
        })
    }

    /// Writes what was kept this run.
    pub fn flush(&self) {
        for (hash, file) in super::lock(&self.kept).drain() {
            if let Err(e) = fs::write(self.path(hash), file) {
                eprintln!("--chunk-cache: {e}");
            }
        }
    }

    fn path(&self, hash: u64) -> PathBuf {
        self.dir.join(format!("{hash:016x}"))
    }

    /// The answer to the server's query `data`.
    pub fn answer(&self, data: &[u8]) -> Result<Option<cfg::CustomPayload>, String> {
        if chunk_ref::read_query(data)
            .map_err(|e| e.to_string())?
            .is_none()
        {
            return Ok(None);
        }
        // `--reconnect` asks again in the run that kept them.
        self.flush();
        let held: Vec<u64> = fs::read_dir(&self.dir)
            .map_err(|e| e.to_string())?
            .flatten()
            .filter_map(|f| u64::from_str_radix(f.file_name().to_str()?, 16).ok())
            .take(chunk_ref::MAX_HELD)
            .collect();
        Ok(Some(cfg::CustomPayload {
            channel: chunk_ref::CHANNEL.into(),
            data: chunk_ref::answer(&held),
        }))
    }

    pub fn message(&self, data: &[u8]) -> Play {
        match chunk_ref::decode(data) {
            Ok(Message::Store(chunk, tags)) => {
                *super::lock(&self.tag) = Some((chunk, tags));
                Play::Nothing
            }
            Ok(Message::Reference(chunk, tags)) => super::lock(&self.kept)
                .get(&chunk.hash)
                .cloned()
                .or_else(|| fs::read(self.path(chunk.hash)).ok())
                .and_then(|file| {
                    let (at, stripped) = file.split_first_chunk::<4>()?;
                    chunk_ref::splice(stripped, u32::from_le_bytes(*at) as usize, &tags)
                })
                .map_or_else(
                    || {
                        Play::Miss(cfg::CustomPayload {
                            channel: chunk_ref::CHANNEL.into(),
                            data: chunk_ref::encode(&Message::Miss(chunk)),
                        })
                    },
                    Play::Chunk,
                ),
            _ => Play::Nothing,
        }
    }

    /// A chunk packet's payload arrived: keep it if the server tagged it.
    pub fn keep(&self, payload: &[u8]) {
        let Some((chunk, tags)) = super::lock(&self.tag).take() else {
            return;
        };
        if tags.start > tags.end || tags.end > payload.len() {
            return;
        }
        let file = [
            &(tags.start as u32).to_le_bytes()[..],
            &payload[..tags.start],
            &payload[tags.end..],
        ]
        .concat();
        super::lock(&self.kept).insert(chunk.hash, file);
    }
}
