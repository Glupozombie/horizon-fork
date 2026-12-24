//! A creative client sends a stack back as it was shown it, and what a server
//! sends does not carry (or that client cannot read) every component. Where the
//! returned stack looks exactly like one the player had, the server's own is
//! kept, so picking an item up and putting it down never strips it.
//!
//! `view` is a server stack as the client gets it and sends it back.
use std::collections::VecDeque;

use horizon_client::{items::ItemStack, lan::hub::Hub};
use horizon_protocol::item::{Component, Stack};

use super::Game;

/// Stacks taken out of slots and not yet put back.
const HELD: usize = 32;

#[derive(Default)]
pub(super) struct CreativeEcho {
    /// Stacks that look different to the client, taken out of a slot: on its
    /// cursor, for all the server knows.
    held: VecDeque<ItemStack>,
    /// This tick's slots filled with just what the client sent: the slot, what
    /// the client sent back and the stack stored there.
    placed: Vec<(usize, ItemStack, ItemStack)>,
}

/// `candidate` with `count`, if the client shown it would send `sent_view`.
fn matching(
    candidate: &ItemStack,
    sent_view: &ItemStack,
    view: &mut impl FnMut(&ItemStack) -> Option<ItemStack>,
) -> Option<ItemStack> {
    if candidate.item != sent_view.item {
        return None;
    }
    let mut kept = candidate.clone();
    kept.count = sent_view.count;
    (view(&kept).as_ref() == Some(sent_view)).then_some(kept)
}

impl CreativeEcho {
    pub(super) fn tick(&mut self) {
        self.placed.clear();
    }

    /// The stack to store for one the client put down: `current` is what the
    /// slot holds, `others` the rest of the inventory (cloned from only when
    /// the client's stack shows components of its own).
    pub(super) fn restore<'a>(
        &mut self,
        slot: Option<usize>,
        sent: ItemStack,
        sent_view: &ItemStack,
        current: Option<&ItemStack>,
        others: impl Iterator<Item = &'a ItemStack>,
        view: &mut impl FnMut(&ItemStack) -> Option<ItemStack>,
    ) -> ItemStack {
        // Written again: whatever was placed there this tick is gone.
        self.placed.retain(|(placed, ..)| Some(*placed) != slot);
        if let Some(kept) = current.and_then(|c| matching(c, sent_view, view)) {
            return kept;
        }
        for i in (0..self.held.len()).rev() {
            if let Some(kept) = matching(&self.held[i], sent_view, view) {
                self.held.remove(i);
                return kept;
            }
        }
        if sent_view.data().is_some() {
            for other in others {
                if let Some(kept) = matching(other, sent_view, view) {
                    return kept;
                }
            }
        }
        if let Some(slot) = slot {
            self.placed.push((slot, sent_view.clone(), sent.clone()));
        }
        sent
    }

    /// `old` left `slot`, or lost part of its count. A client moving a stack
    /// may fill the new slot before it empties the old one: then this returns
    /// that slot with the stack it should have had. `holds` is what a slot has
    /// now: one that has changed since is left alone.
    pub(super) fn taken(
        &mut self,
        slot: usize,
        old: ItemStack,
        holds: impl Fn(usize) -> Option<ItemStack>,
        view: &mut impl FnMut(&ItemStack) -> Option<ItemStack>,
    ) -> Option<(usize, ItemStack)> {
        if view(&old).as_ref() == Some(&old) {
            return None;
        }
        for i in 0..self.placed.len() {
            let (to, sent_view, stored) = &self.placed[i];
            if *to != slot
                && holds(*to).as_ref() == Some(stored)
                && let Some(kept) = matching(&old, sent_view, view)
            {
                let to = *to;
                self.placed.remove(i);
                return Some((to, kept));
            }
        }
        if self.held.len() == HELD {
            self.held.pop_front();
        }
        self.held.push_back(old);
        None
    }
}

/// What this server makes of `net` come back from a client. `split_lines` is
/// left out: a 26.3 client has no field for it.
fn read_back(hub: &Hub, mut net: Stack) -> ItemStack {
    for (_, component) in &mut net.added {
        if let Component::TooltipDisplay { split, .. } = component {
            *split = true;
        }
    }
    net.wire = Default::default();
    hub.stack_from_network(&net)
}

/// `stack` as its client sends it back once shown it.
fn shown(hub: &mut Hub, stack: &ItemStack) -> Option<ItemStack> {
    let net = hub.stack(&Some(stack.clone()))?;
    Some(read_back(hub, net))
}

impl Game<'_> {
    /// The stack to store for `item`, which `conn`'s creative client sent as
    /// `sent` for `slot` (`None`: thrown out of the screen).
    pub(super) fn creative_restore(
        &mut self,
        conn: u32,
        gi: usize,
        slot: Option<usize>,
        sent: &Option<Stack>,
        item: ItemStack,
    ) -> ItemStack {
        let (Some(host), Some(sent)) = (self.lan.as_mut(), sent) else {
            return item;
        };
        let guest = &host.hub.guests[gi];
        let current = slot.and_then(|slot| guest.menu_slot(slot));
        let others: Vec<ItemStack> = if sent.added.is_empty() {
            Vec::new()
        } else {
            (1..46).filter_map(|i| guest.menu_slot(i)).collect()
        };
        let sent_view = read_back(&host.hub, sent.clone());
        let hub = &mut host.hub;
        host.play.entry(conn).or_default().creative_echo.restore(
            slot,
            item,
            &sent_view,
            current.as_ref(),
            others.iter(),
            &mut |s| shown(hub, s),
        )
    }

    /// After a creative client's write: `old` is what `slot` held.
    pub(super) fn creative_taken(&mut self, conn: u32, gi: usize, slot: usize, old: ItemStack) {
        let Some(host) = self.lan.as_mut() else {
            return;
        };
        let kept = host.hub.guests[gi].menu_slot(slot).is_some_and(|new| {
            new.item == old.item && new.same_extra(&old) && new.count >= old.count
        });
        if kept {
            return;
        }
        let guest = &host.hub.guests[gi];
        let inventory: Vec<Option<ItemStack>> = (0..46).map(|i| guest.menu_slot(i)).collect();
        let holds = |i: usize| inventory.get(i).cloned().flatten();
        let hub = &mut host.hub;
        let echo = &mut host.play.entry(conn).or_default().creative_echo;
        if let Some((to, stack)) = echo.taken(slot, old, holds, &mut |s| shown(hub, s)) {
            host.hub.guests.update(gi, |g| {
                g.set_menu_slot(to, Some(stack.clone()));
                g.menu_sent[to] = Some(stack);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A client that is shown the item and count only.
    fn bare(s: &ItemStack) -> Option<ItemStack> {
        Some(ItemStack::new(&s.item, s.count))
    }

    fn hidden() -> ItemStack {
        let mut s = ItemStack::new("minecraft:stick", 1);
        s.data_mut().repair_cost = 3;
        s
    }

    fn plain() -> ItemStack {
        ItemStack::new("minecraft:stick", 1)
    }

    fn put(
        echo: &mut CreativeEcho,
        slot: usize,
        current: Option<&ItemStack>,
        sent: ItemStack,
    ) -> ItemStack {
        let view = sent.clone();
        echo.restore(
            Some(slot),
            sent,
            &view,
            current,
            std::iter::empty(),
            &mut bare,
        )
    }

    #[test]
    fn a_stack_picked_up_and_put_down_keeps_what_the_client_never_saw() {
        let mut echo = CreativeEcho::default();
        assert_eq!(echo.taken(36, hidden(), |_| None, &mut bare), None);
        assert_eq!(put(&mut echo, 37, None, plain()), hidden());
        // Put down once: the next plain stick is just that.
        assert_eq!(put(&mut echo, 38, None, plain()), plain());
    }

    #[test]
    fn a_move_that_fills_the_new_slot_first_keeps_it_too() {
        let mut echo = CreativeEcho::default();
        assert_eq!(put(&mut echo, 9, None, plain()), plain());
        let holds = |i| (i == 9).then(plain);
        assert_eq!(
            echo.taken(36, hidden(), holds, &mut bare),
            Some((9, hidden()))
        );
    }

    #[test]
    fn a_slot_filled_again_since_is_left_alone() {
        let diamond = ItemStack::new("minecraft:diamond", 1);
        let mut echo = CreativeEcho::default();
        put(&mut echo, 9, None, plain());
        put(&mut echo, 9, Some(&plain()), diamond.clone());
        let holds = |_| Some(diamond.clone());
        assert_eq!(echo.taken(36, hidden(), holds, &mut bare), None);
        // Emptied, or changed by the server, is left alone too.
        let mut echo = CreativeEcho::default();
        put(&mut echo, 9, None, plain());
        assert_eq!(echo.taken(36, hidden(), |_| None, &mut bare), None);
    }

    #[test]
    fn a_changed_count_keeps_the_slots_own_stack() {
        let mut echo = CreativeEcho::default();
        let mut four = plain();
        four.count = 4;
        let kept = put(&mut echo, 36, Some(&hidden()), four);
        assert_eq!((kept.count, kept.data()), (4, hidden().data()));
    }
}
