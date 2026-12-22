//! The eager chunk saves a level's regions share. `ChunkMap.saveChunksEagerly` saves at most 20
//! chunks a tick in a level, out of one queue; regions tick a level's chunks on their own threads,
//! each with its own queue, and share those 20 here.
//!
//! A tick here is one tick's length of wall time, counted per level: regions drift, so there is no
//! tick they all share. Each region with a chunk due takes a share in proportion to the chunks in
//! its queue, so a chunk waits about as long whichever region holds it. A share below one chunk a
//! tick adds up until it is one, and a region that found the tick's saves gone is served first
//! the next time, so none goes without.
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};
use std::time::{Duration, Instant};

/// `saveChunksEagerly`'s limit on one level's saves in a tick.
const PER_TICK: u32 = 20;
/// A region not heard from for this many ticks holds no share any more: merged, split or gone.
const FORGET_AFTER: u64 = 40;

#[derive(Default)]
pub struct EagerBudget {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    tick_start: Option<Instant>,
    tick: u64,
    left: u32,
    regions: Vec<Region>,
}

struct Region {
    id: u64,
    queued: usize,
    /// Saves earned and not yet taken.
    credit: f64,
    /// The tick it last asked in.
    asked: u64,
    /// Saves it had earned but found taken.
    owed: u32,
}

/// The saves one [`EagerBudget::claim`] allows.
#[derive(Clone, Copy, Debug)]
pub struct EagerGrant {
    pub saves: usize,
    id: u64,
    tick: u64,
}

impl EagerBudget {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The saves a region may make now, of `due` chunks, with `queued` chunks in its queue.
    /// `region` is its place among the level's regions, kept by the caller between ticks.
    pub fn claim(
        &self,
        region: &mut Option<u64>,
        due: usize,
        queued: usize,
        now: Instant,
        tick_length: Duration,
    ) -> EagerGrant {
        static IDS: AtomicU64 = AtomicU64::new(0);
        let id = *region.get_or_insert_with(|| IDS.fetch_add(1, Ordering::Relaxed));
        let mut state = self.state();
        let start = match state.tick_start {
            Some(start) => start,
            None => {
                state.left = PER_TICK;
                now
            }
        };
        let tick_nanos = tick_length.as_nanos().max(1);
        let passed = now.saturating_duration_since(start).as_nanos() / tick_nanos;
        state.tick_start = Some(start);
        if passed > 0 {
            state.tick += passed as u64;
            state.left = PER_TICK;
            state.tick_start = Some(
                start + Duration::from_nanos((passed * tick_nanos).min(u64::MAX.into()) as u64),
            );
        }
        let tick = state.tick;
        state.regions.retain(|r| tick - r.asked <= FORGET_AFTER);
        let index = match state.regions.iter().position(|r| r.id == id) {
            Some(index) => index,
            None => {
                state.regions.push(Region {
                    id,
                    queued: 0,
                    credit: 0.0,
                    // A new region earns its first tick at once.
                    asked: tick.wrapping_sub(1),
                    owed: 0,
                });
                state.regions.len() - 1
            }
        };
        state.regions[index].queued = queued.max(due);
        let all: usize = state.regions.iter().map(|r| r.queued).sum();
        // Those served first: they asked in an earlier tick, lately, and found none left.
        let reserved: u32 = state
            .regions
            .iter()
            .filter(|r| r.id != id && r.asked < tick && tick - r.asked <= 2)
            .map(|r| r.owed)
            .sum();
        let open = state.left.saturating_sub(reserved);
        let mine = &mut state.regions[index];
        let rate = f64::from(PER_TICK) * mine.queued as f64 / all.max(PER_TICK as usize) as f64;
        let elapsed = tick.wrapping_sub(mine.asked);
        mine.credit = (mine.credit + rate * elapsed as f64).min(f64::from(PER_TICK));
        mine.asked = tick;
        let earned = ((mine.credit + 1e-9) as usize).min(due) as u32;
        let saves = earned.min(open);
        mine.owed = earned - saves;
        mine.credit -= f64::from(saves);
        state.left -= saves;
        EagerGrant {
            saves: saves as usize,
            id,
            tick,
        }
    }

    /// Give back what a grant allowed and was not saved (the tick or the writer had no room).
    pub fn refund(&self, grant: EagerGrant, unused: usize) {
        let unused = unused.min(grant.saves) as u32;
        let mut state = self.state();
        if state.tick == grant.tick {
            state.left += unused;
        }
        if let Some(region) = state.regions.iter_mut().find(|r| r.id == grant.id) {
            region.credit = (region.credit + f64::from(unused)).min(f64::from(PER_TICK));
        }
    }

    /// A region with nothing due leaves its share to the others.
    pub fn release(&self, region: &mut Option<u64>) {
        if let Some(id) = region.take() {
            self.state().regions.retain(|r| r.id != id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: Duration = Duration::from_millis(50);

    /// Each region's saves over `ticks`, every region asking once a tick in the same order with
    /// as many chunks in its queue as `queued` says, all of them due.
    fn run(queued: &[usize], ticks: u32) -> Vec<Vec<usize>> {
        let budget = EagerBudget::default();
        let start = Instant::now();
        let mut ids = vec![None; queued.len()];
        (0..ticks)
            .map(|tick| {
                queued
                    .iter()
                    .zip(&mut ids)
                    .map(|(&queued, id)| {
                        let due = queued.min(20);
                        budget
                            .claim(id, due, queued, start + TICK * tick, TICK)
                            .saves
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn a_levels_regions_save_at_most_twenty_chunks_a_tick_together() {
        // `ChunkMap.saveChunksEagerly` stops at 20 for a level.
        for regions in [2, 7, 40, 100] {
            let saves = run(&vec![500; regions], 200);
            for (tick, saves) in saves.iter().enumerate() {
                let total: usize = saves.iter().sum();
                assert!(total <= 20, "{regions} regions, tick {tick}: {total}");
            }
            // And the 20 are used, after the shares below one chunk have added up.
            let used: usize = saves[100..].iter().flatten().sum();
            assert!(used >= 19 * 100, "{regions} regions used {used}");
        }
    }

    #[test]
    fn no_region_goes_without_and_a_longer_queue_saves_more() {
        // One region holding most of the level's queue, and 49 small ones.
        let mut queued = vec![3; 49];
        queued.push(4000);
        let saves = run(&queued, 2000);
        // All 4147 chunks take 208 ticks at 20 a tick; no region waits longer than that twice.
        for region in 0..queued.len() {
            let mut last = 0;
            for (tick, saves) in saves.iter().enumerate() {
                if saves[region] > 0 {
                    last = tick;
                }
                assert!(
                    tick - last <= 416,
                    "region {region} unserved at tick {tick}"
                );
            }
        }
        let total = |region: usize| saves.iter().map(|s| s[region]).sum::<usize>();
        assert!(total(49) > 100 * total(0));
    }

    #[test]
    fn a_region_with_nothing_due_leaves_its_share_and_unsaved_grants_come_back() {
        let budget = EagerBudget::default();
        let now = Instant::now();
        let (mut a, mut b) = (None, None);
        assert_eq!(budget.claim(&mut a, 20, 100, now, TICK).saves, 20);
        assert_eq!(budget.claim(&mut b, 20, 100, now, TICK).saves, 0);
        budget.release(&mut a);
        // The next tick, `b` is alone and takes all 20.
        let grant = budget.claim(&mut b, 20, 100, now + TICK, TICK);
        assert_eq!(grant.saves, 20);
        budget.refund(grant, 15);
        assert_eq!(budget.claim(&mut b, 20, 100, now + TICK, TICK).saves, 15);
    }
}
