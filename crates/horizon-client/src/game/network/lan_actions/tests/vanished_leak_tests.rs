//! What a vanished staff member does must not reach players who can't see them.
use super::*;
use crate::game::lan_mobs::view_tests::game_of;
use horizon_client::lan::{Out, guest::InboxItem};
use horizon_protocol::packets::{Empty, play, play::Serverbound as S};
use std::sync::mpsc::Receiver;

fn vanish(game: &mut Game<'_>, uuid: u128) {
    let node = mod_api::PermissionNode::new(
        "staff-tools.vanish.see",
        mod_api::PermissionValueType::Boolean,
    );
    assert!(game.lan.as_mut().unwrap().hub.set_node_hidden(uuid, Some(node)));
}

fn packets(received: &[(u32, Receiver<Out>)], conn: u32) -> usize {
    let rx = &received.iter().find(|r| r.0 == conn).unwrap().1;
    std::iter::from_fn(|| rx.try_recv().ok()).count()
}

#[test]
#[ignore = "daily"]
fn a_vanished_guests_own_sounds_reach_no_one() {
    let mut resources = None;
    let (mut game, received) = game_of(&mut resources, &[(2, "Staff", 8.5), (3, "Guest", 9.5)]);
    game.tick_guests();
    packets(&received, 3);
    game.own_sound(2, "minecraft:entity.player.swim", 1.0, 1.0);
    assert!(packets(&received, 3) > 0, "a visible guest is heard");
    vanish(&mut game, 2);
    packets(&received, 3);
    game.own_sound(2, "minecraft:entity.player.swim", 1.0, 1.0);
    assert_eq!(packets(&received, 3), 0);
}

#[test]
#[ignore = "daily"]
fn a_sound_bound_to_a_vanished_guest_reaches_no_one() {
    let mut resources = None;
    let (mut game, received) = game_of(&mut resources, &[(2, "Staff", 8.5), (3, "Guest", 9.5)]);
    game.tick_guests();
    let emitter = game.lan.as_ref().unwrap().hub.guest(2).unwrap().entity_id as u32;
    for vanished in [false, true] {
        if vanished {
            vanish(&mut game, 2);
        }
        packets(&received, 3);
        game.audio.capture = Some(Default::default());
        let riptide = crate::game::level_sounds::LevelSound::new(
            "minecraft:item.trident.riptide_1",
            [8.5, 100.0, 8.5],
            1.0,
            1.0,
        );
        game.play_bound_sound(riptide, emitter, None);
        game.lan_broadcast_effects();
        assert_eq!(packets(&received, 3) == 0, vanished, "vanished {vanished}");
    }
}

#[test]
#[ignore = "daily"]
fn a_vanished_guest_is_neither_needed_nor_counted_for_sleeping() {
    let mut resources = None;
    let (mut game, _received) = game_of(&mut resources, &[(2, "Staff", 8.5), (3, "Guest", 9.5)]);
    game.tick_guests();
    let hub = &mut game.lan.as_mut().unwrap().hub;
    hub.update_guest(2, |g| g.bed = Some([8, 100, 8]));
    let (active, sleeping, _) = game.sleep_counts();
    vanish(&mut game, 2);
    assert_eq!(
        game.sleep_counts(),
        (active - 1, sleeping - 1, 0),
        "the vanished sleeper is out of both counts"
    );
}

#[test]
#[ignore = "daily"]
fn a_vanished_guests_landing_leaves_farmland_alone() {
    for vanished in [false, true] {
        let mut resources = None;
        let (mut game, _received) = game_of(&mut resources, &[(2, "Staff", 8.5)]);
        let farmland = game
            .pack
            .assets
            .registry
            .default_state("minecraft:farmland")
            .unwrap();
        game.world.set(8, 99, 8, farmland).unwrap();
        game.tick_guests();
        if vanished {
            vanish(&mut game, 2);
        }
        let hub = &mut game.lan.as_mut().unwrap().hub;
        hub.update_guest(2, |g| {
            g.position = [8.5, 104.0, 8.5];
            g.previous_position = g.position;
            g.on_ground = false;
        });
        // One move of four blocks onto the farmland's top.
        hub_move(&mut game, 99.9375, true);
        game.tick_guests();
        assert_eq!(
            game.world.block(8, 99, 8) == farmland,
            vanished,
            "vanished {vanished}"
        );
    }
}

/// A client tick that moved guest 2 to height `y`, as its packets say.
fn hub_move(game: &mut Game<'_>, y: f64, ground: bool) {
    game.lan.as_mut().unwrap().hub.update_guest(2, |g| {
        let [x, _, z] = g.position;
        for packet in [
            S::MovePlayerPos(play::MovePlayerPos {
                x,
                y,
                z,
                flags: u8::from(ground),
            }),
            S::ClientTickEnd(Empty),
        ] {
            g.inbox.push_back(InboxItem::Packet(packet, None));
        }
    });
    game.tick_lan_packets();
}
