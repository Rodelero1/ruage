//! A goal floor for target-less walks (Spec gap 1, restated 2026-12-11).
//!
//! Two villagers ordered to the same tile: the first arrival stops on the goal, and the second holds
//! at contact with the man holding it - the seat-holder refusal fires for a walk that names no body,
//! exactly as it does for one that names its target. Restated because the 0.000 stack does not
//! reproduce on this tree: the staggered shape holds at 11,495 raw against the 8,000 reach, and what
//! it pins is stand-vs-arrive - the waiter stands at contact with its order live (P5 ruled
//! stand-and-retry) instead of finishing on top of the holder. The idle-separated control arrives at
//! contact and goes Idle.

use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, Task, World};

mod common;

fn place(world: &mut World, id: u32, unit: u32, tile: (i64, i64)) -> EntityId {
    let scale = world.scale();
    let id = EntityId(id);
    world
        .submit_checked(Command::Spawn {
            id,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(unit),
            position: (
                Fixed::from_raw(tile.0 * scale + scale / 2),
                Fixed::from_raw(tile.1 * scale + scale / 2),
            ),
            speed: Fixed::parse("1.0", scale).expect("a walking speed"),
            hp: 40,
            amount: 0,
        })
        .expect("spawn");
    world.step().expect("step");
    id
}

fn is_idle(world: &World, id: EntityId) -> bool {
    world
        .entity(id)
        .is_some_and(|entity| matches!(entity.task, Task::Idle))
}

fn still_walking(world: &World, id: EntityId) -> bool {
    world
        .entity(id)
        .is_some_and(|entity| matches!(entity.task, Task::Move { .. }))
}

/// Step until `id` goes idle, or panic naming the waiter: a first arrival that never finishes is a
/// finding of its own, not a pass.
fn until_idle(world: &mut World, id: EntityId, who: &str) {
    for _ in 0..2_000 {
        if is_idle(world, id) {
            return;
        }
        world.step().expect("step");
    }
    panic!("{who} never finished its walk to the goal tile");
}

/// The floor both shapes share: never on top of the holder.
fn assert_floor(world: &World, waiter: EntityId, holder: EntityId) {
    let reach = world.reach_between(waiter, holder).raw();
    let (pa, pb) = (
        world.position(holder).expect("alive"),
        world.position(waiter).expect("alive"),
    );
    let (dx, dy) = (pb.0.raw() - pa.0.raw(), pb.1.raw() - pa.1.raw());
    let squared = dx * dx + dy * dy;
    assert!(
        squared >= reach * reach,
        "the second arrival sits {} raw units from the first, inside the {reach} their footprints need",
        (squared as f64).sqrt() as i64
    );
}

#[test]
fn a_staggered_arrival_stands_at_contact_with_its_order_live() {
    let Some(mut world) = common::fresh() else {
        return;
    };
    let villager = world
        .role_unit("villager")
        .expect("the pack has a villager");
    let goal = (30, 20);

    // **Staggered, not idle-separated.** Both walks are live when the second is ordered - one tick
    // apart, so no two routes share a creation tick.
    let a = place(&mut world, 9101, villager, (20, 20));
    world
        .submit_checked(Command::Move {
            target: None,
            unit: a,
            to: goal,
        })
        .expect("move");
    world.step().expect("the stagger lands");

    let b = place(&mut world, 9102, villager, (20, 22));
    world
        .submit_checked(Command::Move {
            target: None,
            unit: b,
            to: goal,
        })
        .expect("move");
    for _ in 0..2_000 {
        world.step().expect("step");
    }
    assert!(is_idle(&world, a), "the first arrival never finished");
    // **Stand, not arrival (P5).** The goal is held, so the walk cannot arrive: the man waits at
    // contact with his route intact until the player re-tasks, exactly as a blocked gather does.
    assert!(
        still_walking(&world, b),
        "the staggered waiter should stand with its order live, not go Idle on a held goal"
    );
    assert_floor(&world, b, a);
}

#[test]
fn an_idle_separated_arrival_takes_the_goal_at_contact() {
    let Some(mut world) = common::fresh() else {
        return;
    };
    let villager = world
        .role_unit("villager")
        .expect("the pack has a villager");
    let goal = (30, 20);

    let a = place(&mut world, 9103, villager, (20, 20));
    world
        .submit_checked(Command::Move {
            target: None,
            unit: a,
            to: goal,
        })
        .expect("move");
    until_idle(&mut world, a, "the first arrival");

    let b = place(&mut world, 9104, villager, (20, 22));
    world
        .submit_checked(Command::Move {
            target: None,
            unit: b,
            to: goal,
        })
        .expect("move");
    until_idle(&mut world, b, "the second arrival");
    assert_floor(&world, b, a);
}
