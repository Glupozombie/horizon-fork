//! The bodies of a frame's ordinary mobs posed on the frame pool. Each part of
//! the pool poses a run of mobs into its own [`SkinFrame`], reading the model
//! store together; the game then appends them to the frame's one mob by mob, in
//! the order it draws them, so the jobs and their output vertices are the ones
//! a single thread writes. A mob whose model the store lacks is left to the
//! game, which stores it and draws it in its place.

use super::render::{self, HeldTransforms, RenderPacks, WornArmor};
use super::skin::{Rotations, Skin, SkinModels};
use super::{Mob, MobData};
use crate::gfx::entity_skin::{SkinFrame, SkinJob};
use crate::mesher::Vertex;
use std::cell::RefCell;
use std::ops::Range;
use std::sync::{Mutex, PoisonError};

/// Fewer bodies than this are posed where they are drawn: waking the helpers
/// costs more than they save.
pub const MIN_BODIES: usize = 48;

/// One mob's body to pose.
pub struct Body<'a> {
    pub mob: &'a Mob,
    pub light: u32,
    pub worn: WornArmor<'a>,
}

/// One part of the pool's run of mobs.
#[derive(Default)]
struct Chunk {
    frame: SkinFrame,
    out: Vec<Vertex>,
    bodies: Vec<Posed>,
}

/// Where one mob's draws are in its chunk.
struct Posed {
    parts: Range<usize>,
    jobs: Range<usize>,
    vertices: Range<u32>,
    out: Range<usize>,
    bounds: Option<(glam::Vec3, glam::Vec3)>,
    hands: [Option<glam::Mat4>; 2],
    missed: bool,
}

/// What [`Bodies::append`] added for one mob: the bounds of what it drew on the
/// GPU, and where its hands hold.
pub struct Appended {
    pub bounds: Option<(glam::Vec3, glam::Vec3)>,
    pub hands: HeldTransforms,
}

/// The posed bodies, taken in the order they were given.
pub struct Bodies {
    chunks: Vec<Chunk>,
    chunk: usize,
    /// The bodies in the chunks before `chunk`.
    before: usize,
}

thread_local! {
    /// The render thread's spare chunks: their buffers keep their size from frame to frame.
    static SPARE: RefCell<Vec<Chunk>> = const { RefCell::new(Vec::new()) };
    static ROTATIONS: RefCell<Rotations> = RefCell::new(Rotations::default());
}

/// Poses `bodies` against `models` on the frame pool.
pub fn pose<S: std::hash::BuildHasher + Sync>(
    models: &SkinModels,
    bodies: &[Body<'_>],
    alpha: f32,
    camera: glam::DVec3,
    sprites: &std::collections::HashMap<String, crate::hud::Rect, S>,
    data: &MobData,
    packs: &RenderPacks<'_>,
) -> Bodies {
    let spare = Mutex::new(SPARE.take());
    let mut chunks = Vec::new();
    crate::par::extend_frame(bodies, true, &mut chunks, |part, done| {
        let mut chunk: Chunk = spare
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop()
            .unwrap_or_default();
        chunk.frame.clear_draws();
        chunk.out.clear();
        chunk.bodies.clear();
        let lookup = |name: &str| sprites.get(name).map(|r| [r.u0, r.v0, r.u1, r.v1]);
        ROTATIONS.with_borrow_mut(|rotations| {
            for body in part {
                let (jobs, parts, vertices) = chunk.frame.mark();
                let start = chunk.out.len();
                let mut hands = HeldTransforms::default();
                let mut skin = Skin::shared(models, rotations, &mut chunk.frame);
                render::render_skinned_with_packs(
                    body.mob,
                    alpha,
                    camera,
                    &lookup,
                    body.light,
                    data,
                    packs,
                    &body.worn,
                    Default::default(),
                    None,
                    &mut chunk.out,
                    &mut skin,
                    Some(&mut hands),
                );
                let (bounds, missed) = (skin.bounds, skin.missed);
                chunk.bodies.push(Posed {
                    parts: parts..chunk.frame.parts.len(),
                    jobs: jobs..chunk.frame.jobs.len(),
                    vertices: vertices..chunk.frame.vertices,
                    out: start..chunk.out.len(),
                    bounds,
                    hands: hands.0,
                    missed,
                });
            }
        });
        done.push(chunk);
    });
    SPARE.set(spare.into_inner().unwrap_or_else(PoisonError::into_inner));
    Bodies {
        chunks,
        chunk: 0,
        before: 0,
    }
}

impl Bodies {
    /// Appends the draws of body `index` of those given, never one before the
    /// last asked for, to `frame` and `out`; `None` when it has to be drawn here
    /// instead.
    pub fn append(
        &mut self,
        index: usize,
        frame: &mut SkinFrame,
        out: &mut Vec<Vertex>,
    ) -> Option<Appended> {
        while index - self.before >= self.chunks.get(self.chunk)?.bodies.len() {
            self.before += self.chunks[self.chunk].bodies.len();
            self.chunk += 1;
        }
        let chunk = &self.chunks[self.chunk];
        let posed = &chunk.bodies[index - self.before];
        if posed.missed {
            return None;
        }
        out.extend_from_slice(&chunk.out[posed.out.clone()]);
        let parts = (frame.parts.len() as u32).wrapping_sub(posed.parts.start as u32);
        let dst = frame.vertices.wrapping_sub(posed.vertices.start);
        frame
            .parts
            .extend_from_slice(&chunk.frame.parts[posed.parts.clone()]);
        frame
            .jobs
            .extend(chunk.frame.jobs[posed.jobs.clone()].iter().map(|&job| SkinJob {
                part: job.part.wrapping_add(parts),
                dst: job.dst.wrapping_add(dst),
                ..job
            }));
        frame.vertices += posed.vertices.end - posed.vertices.start;
        Some(Appended {
            bounds: posed.bounds,
            hands: HeldTransforms(posed.hands),
        })
    }
}

impl Drop for Bodies {
    fn drop(&mut self) {
        let chunks = std::mem::take(&mut self.chunks);
        let _ = SPARE.try_with(|spare| spare.borrow_mut().extend(chunks));
    }
}
