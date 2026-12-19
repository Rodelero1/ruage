//! **A farm takes one farmer, and an empty one leaves a husk** (owner, 2026-11-04):
//!
//! *"Only 1 farmer per farm (can be constructed by multiple, but only 1 can farm once construction is finished). Once farm
//! expires, it decays and can/needs to be replanted. It will cost 60 wood"* ... *"Husk is effect only ... It obstructs nothing as
//! if it was not there"* ... *"if there is no empty farm nearby, villager becomes idle"*.
//!
//! Written before the implementation (D7, SPEC §11).

use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, Task, World};

mod common;

fn fresh() -> Option<World> {
    common::fresh_plain()
}

fn next_id(world: &World) -> u32 {
    world
        .entities()
        .iter()
        .map(|entity| entity.id.0)
        .max()
        .unwrap_or(0)
        + 1
}

/// A finished farm on clear ground, holding `food` **whole** units.
fn a_farm(world: &mut World, at: (i64, i64), food: i64) -> EntityId {
    let scale = world.scale();
    a_farm_at(world, (at.0 * scale, at.1 * scale), food)
}

/// The same plot anchored at an arbitrary **point**, which is what `Command::Spawn` is handed: the middle of a tile is as
/// legal as its corner, and a scenario or a saved game may carry either.
fn a_farm_at(world: &mut World, at: (i64, i64), food: i64) -> EntityId {
    let id = EntityId(next_id(world));
    world
        .submit_checked(Command::Spawn {
            id,
            player: 1,
            kind: EntityKind::Building,
            unit: world.role_unit("farm"),
            position: (Fixed::from_raw(at.0), Fixed::from_raw(at.1)),
            speed: Fixed::ZERO,
            hp: 480,
            // `amount` in a Spawn is **whole units**: the engine scales it.
            amount: u32::try_from(food).expect("in range"),
        })
        .expect("a farm on clear ground");
    world.step().expect("one tick");
    id
}

fn a_villager(world: &mut World, at: (i64, i64)) -> EntityId {
    let id = EntityId(next_id(world));
    let scale = world.scale();
    world
        .submit_checked(Command::Spawn {
            id,
            player: 1,
            kind: EntityKind::Unit,
            unit: world.role_unit("villager"),
            position: (Fixed::from_raw(at.0 * scale), Fixed::from_raw(at.1 * scale)),
            speed: Fixed::from_raw(scale * 8 / 10),
            hp: 25,
            amount: 0,
        })
        .expect("a villager on clear ground");
    world.step().expect("one tick");
    id
}

/// Three clear tiles in a row, away from the seeded base.
fn clear_ground(world: &World) -> (i64, i64) {
    for y in 40..50u16 {
        for x in 40..50u16 {
            if world.is_free_ground(x, y)
                && world.is_free_ground(x + 3, y)
                && world.is_free_ground(x, y + 3)
                && world.is_free_ground(x + 1, y + 3)
                && world.is_free_ground(x + 2, y + 3)
                && world.is_free_ground(x + 3, y + 3)
            {
                return (i64::from(x), i64::from(y));
            }
        }
    }
    panic!("no clear ground on the map");
}

fn working_on(world: &World, who: EntityId) -> Option<EntityId> {
    match world.entity(who).map(|entity| entity.task) {
        Some(Task::Gather { node, .. }) => Some(node),
        _ => None,
    }
}

#[test]
fn a_second_farmer_goes_to_a_free_farm() {
    let Some(mut world) = fresh() else {
        return;
    };
    let (x, y) = clear_ground(&world);
    let farm_a = a_farm(&mut world, (x, y), 50);
    let farm_b = a_farm(&mut world, (x + 3, y), 50);
    let first = a_villager(&mut world, (x, y + 3));
    let second = a_villager(&mut world, (x + 1, y + 3));

    world
        .submit_checked(Command::Gather {
            villager: first,
            node: farm_a,
        })
        .expect("the first farmer takes his farm");
    world
        .submit_checked(Command::Gather {
            villager: second,
            node: farm_a,
        })
        .expect("a second order is taken, and redirected");
    world.step().expect("stepping");

    assert_eq!(
        working_on(&world, first),
        Some(farm_a),
        "the first farmer keeps the farm he was sent to"
    );
    assert_eq!(
        working_on(&world, second),
        Some(farm_b),
        "the second goes to the free farm instead of standing on the first man's crop"
    );
}

/// **A plot's reach is its ground, not the point it is anchored at.** `Command::Spawn` puts a building wherever it is told,
/// so a plot may stand anchored at the **middle** of a tile; its nearest free ring tile is then one and a half tiles away on
/// both axes, and a reach measured to the anchor *point* refused the order outright - a man could not be sent to a plot
/// standing in the open three tiles away. The measure is the gap to the **footprint**, which is the shape of the game's own
/// arrival test (a box gap): a stand that touches the plot's ground is a stand.
#[test]
fn a_man_sent_to_a_plot_anchored_at_a_tiles_middle_works_it() {
    let Some(mut world) = fresh() else {
        return;
    };
    let (x, y) = clear_ground(&world);
    let scale = world.scale();
    // The middle of the anchor tile: half a tile east and south of the corner `a_farm` uses.
    let farm = a_farm_at(
        &mut world,
        (x * scale + scale / 2, y * scale + scale / 2),
        50,
    );
    let farmer = a_villager(&mut world, (x + 3, y + 3));
    world
        .submit_checked(Command::Gather {
            villager: farmer,
            node: farm,
        })
        .expect("a plot three tiles away on open ground: the order must be taken");

    let before = world.entity(farm).expect("the plot").amount.raw();
    for _ in 0..400 {
        world.step().expect("stepping");
    }
    let after = world.entity(farm).expect("the plot").amount.raw();
    assert!(
        after < before,
        "the man walks over and takes food out of it: {before} -> {after}"
    );
}

#[test]
fn a_second_farmer_with_no_free_farm_becomes_idle() {
    let Some(mut world) = fresh() else {
        return;
    };
    let (x, y) = clear_ground(&world);
    let farm = a_farm(&mut world, (x, y), 50);
    let first = a_villager(&mut world, (x, y + 3));
    let second = a_villager(&mut world, (x + 1, y + 3));

    world
        .submit_checked(Command::Gather {
            villager: first,
            node: farm,
        })
        .expect("the first farmer takes the farm");
    world
        .submit_checked(Command::Gather {
            villager: second,
            node: farm,
        })
        .expect("the order is taken and answered with an idle villager");
    world.step().expect("stepping");

    assert_eq!(working_on(&world, first), Some(farm));
    assert_eq!(
        world.entity(second).map(|entity| entity.task),
        Some(Task::Idle),
        "with no free farm anywhere, the second villager is idle rather than a second man on one crop"
    );
}

/// **"Nearby" means nearby** (the owner's word). A free farm on the other side of the map is not offered to a second farmer:
/// he stands idle, which is what "2 C" says, rather than walking 40 tiles to a field nobody sent him to.
#[test]
fn a_free_farm_far_away_does_not_take_the_second_farmer() {
    let Some(mut world) = fresh() else {
        return;
    };
    let (x, y) = clear_ground(&world);
    let here = a_farm(&mut world, (x, y), 50);
    // A free plot far from the working one: beyond `[farm] free_farm_radius`.
    let far = a_farm(&mut world, (x + 40, y), 50);
    let first = a_villager(&mut world, (x, y + 3));
    let second = a_villager(&mut world, (x + 1, y + 3));

    world
        .submit_checked(Command::Gather {
            villager: first,
            node: here,
        })
        .expect("the first farmer takes the near farm");
    world
        .submit_checked(Command::Gather {
            villager: second,
            node: here,
        })
        .expect("the order is taken");
    world.step().expect("stepping");

    assert_eq!(working_on(&world, first), Some(here));
    assert_ne!(
        working_on(&world, second),
        Some(far),
        "a plot 40 tiles away is not nearby: the villager idles instead"
    );
    assert_eq!(
        world.entity(second).map(|entity| entity.task),
        Some(Task::Idle),
        "with no free farm nearby, the second villager is idle"
    );
}

/// **Both orders in the same tick**, which is what a box selection sends: the second must not slip in before the first has a
/// task. This is the case a check that runs only "when the order is applied" can miss, so it is tested separately.
#[test]
fn two_orders_in_one_tick_still_take_two_farms() {
    let Some(mut world) = fresh() else {
        return;
    };
    let (x, y) = clear_ground(&world);
    let a = a_farm(&mut world, (x, y), 50);
    let b = a_farm(&mut world, (x + 3, y), 50);
    let first = a_villager(&mut world, (x, y + 3));
    let second = a_villager(&mut world, (x + 1, y + 3));

    // Both submitted before any tick runs.
    world
        .submit_checked(Command::Gather {
            villager: first,
            node: a,
        })
        .expect("first order");
    world
        .submit_checked(Command::Gather {
            villager: second,
            node: a,
        })
        .expect("second order, same tick");
    world.step().expect("stepping");

    let one = working_on(&world, first);
    let two = working_on(&world, second);
    assert_eq!(one, Some(a), "the first keeps the farm he named");
    assert_eq!(
        two,
        Some(b),
        "and the second gets the other plot, not the same one"
    );
}

/// **A villager whose farm turns into a husk and then vanishes is not left holding a dead id.** He takes the last load home,
/// the husk's while passes, and the entity goes: the villager must end up doing something - idle or at another node - rather
/// than standing with a task that names a thing which no longer exists.
#[test]
fn a_villager_survives_his_farm_vanishing() {
    let Some(mut world) = fresh() else {
        return;
    };
    let (x, y) = clear_ground(&world);
    let farm = a_farm(&mut world, (x, y), 1);
    let farmer = a_villager(&mut world, (x, y + 3));
    world
        .submit_checked(Command::Gather {
            villager: farmer,
            node: farm,
        })
        .expect("a farm with one unit of food");

    // Past the husk's whole life and well beyond: the entity is gone, and the villager has had time to settle.
    for _ in 0..30 * 40 + 1200 {
        world.step().expect("stepping");
    }
    assert!(world.entity(farm).is_none(), "the husk is gone");
    let task = world.entity(farmer).map(|entity| entity.task);
    assert!(
        !matches!(task, Some(Task::Gather { node, .. }) if node == farm),
        "the villager still holds the vanished farm as his node: {task:?}"
    );
    assert!(
        world.entity(farmer).is_some(),
        "and he is still on the map, not removed with the husk"
    );
}

#[test]
fn an_emptied_farm_leaves_a_husk_that_nothing_blocks_and_then_goes() {
    let Some(mut world) = fresh() else {
        return;
    };
    let (x, y) = clear_ground(&world);
    let scale = world.scale();
    // One whole unit of food: a single take empties it.
    let farm = a_farm(&mut world, (x, y), 1);
    let farmer = a_villager(&mut world, (x, y + 3));
    world
        .submit_checked(Command::Gather {
            villager: farmer,
            node: farm,
        })
        .expect("a farm with food is workable");

    // Long enough to walk over and take the one unit; well inside the husk's while.
    for _ in 0..300 {
        world.step().expect("stepping");
    }
    let husk = world
        .entity(farm)
        .expect("the husk is still on the map: vanishing takes some time");
    assert!(
        world.is_expired_farm(farm),
        "a farm with nothing left is a husk: the panel and the plot both read it that way"
    );
    assert!(
        husk.amount.raw() <= 0,
        "and it holds no food, so nothing can be gathered from it"
    );

    // **It obstructs nothing**: a villager walks over the husk's own ground.
    let over = (husk.position.0, husk.position.1);
    world.submit(Command::Move {
        target: None,
        unit: farmer,
        to: (
            u16::try_from(over.0.raw() / scale).expect("in range"),
            u16::try_from(over.1.raw() / scale).expect("in range"),
        ),
    });
    let mut reached = false;
    for _ in 0..600 {
        world.step().expect("stepping");
        if let Some(at) = world.position(farmer) {
            let dx = at.0.raw() - over.0.raw();
            let dy = at.1.raw() - over.1.raw();
            if dx * dx + dy * dy < scale * scale {
                reached = true;
                break;
            }
        }
    }
    assert!(
        reached,
        "the villager cannot stand where the husk is: a husk is effect only and obstructs nothing"
    );

    // **And then it goes**, after its own while (30 s of content, 40 ticks a second).
    for _ in 0..30 * 40 + 400 {
        world.step().expect("stepping");
    }
    assert!(
        world.entity(farm).is_none(),
        "a husk is a picture, not a building: it vanishes after its while"
    );
}

/// The three farm work spots as eighths of the plot (ADR 0035 invariant 4, owner diagram
/// `graph.png`): Stop 1 upper-left, Stop 2 lower-left, Stop 3 right-middle, looped 1->2->3.
/// The fixture's own fractions, read off the diagram's centred work zone independently of the
/// engine's constants, so a wrong spot in the engine disagrees here.
const SPOT_EIGHTHS: [(i64, i64); 3] = [(3, 3), (3, 5), (5, 4)];

/// Spot centres in raw units for a plot `(left, top, right, bottom)`.
fn spot_centres(plot: (i64, i64, i64, i64)) -> [(i64, i64); 3] {
    let (l, t, r, b) = plot;
    SPOT_EIGHTHS.map(|(nx, ny)| (l + nx * (r - l) / 8, t + ny * (b - t) / 8))
}

/// Which spot's neighbourhood (Chebyshev `tol`) a point is in, if any.
fn spot_zone(point: (Fixed, Fixed), centres: &[(i64, i64); 3], tol: i64) -> Option<usize> {
    centres
        .iter()
        .position(|(cx, cy)| (point.0.raw() - cx).abs() <= tol && (point.1.raw() - cy).abs() <= tol)
}

/// One cycle fixture: the world, its farm and farmer, and the plot as `(left, top, right, bottom)`
/// in raw units.
struct CycleScene {
    world: World,
    farm: EntityId,
    farmer: EntityId,
    plot: (i64, i64, i64, i64),
    trees: Vec<EntityId>,
}

/// A farm with 175 food (content's base `food_per_farm`) on clear ground, and one farmer spawned
/// inside the plot's middle tile, ordered onto it. Spawning inside is the fixture's shortcut past
/// the approach walk, which the cycle tests are not about.
fn cycle_scene() -> Option<CycleScene> {
    let mut world = fresh()?;
    let (x, y) = clear_ground(&world);
    let farm = a_farm(&mut world, (x, y), 175);
    let scale = world.scale();
    let farmer = EntityId(next_id(&world));
    world
        .submit_checked(Command::Spawn {
            id: farmer,
            player: 1,
            kind: EntityKind::Unit,
            unit: world.role_unit("villager"),
            position: (
                Fixed::from_raw((x + 1) * scale + scale / 2),
                Fixed::from_raw((y + 1) * scale + scale / 2),
            ),
            speed: Fixed::from_raw(scale * 8 / 10),
            hp: 25,
            amount: 0,
        })
        .expect("a farmer inside the plot");
    world.step().expect("the farmer lands");
    world
        .submit_checked(Command::Gather {
            villager: farmer,
            node: farm,
        })
        .expect("a gather order on the farm");
    let plot = (x * scale, y * scale, (x + 3) * scale, (y + 3) * scale);
    Some(CycleScene {
        world,
        farm,
        farmer,
        plot,
        trees: Vec::new(),
    })
}

fn on_farm(world: &World, farmer: EntityId, farm: EntityId) -> bool {
    matches!(world.entity(farmer).map(|e| e.task), Some(Task::Gather { node, .. }) if node == farm)
}

/// **ADR 0035 invariant 4, farm exception**: a farmer cycles the three fixed spots in loop order
/// (upper-left, lower-left, right-middle, back to upper-left) inside the plot while gathering.
#[test]
fn a_farmer_cycles_the_three_spots_in_loop_order() {
    let Some(CycleScene {
        mut world,
        farm,
        farmer,
        plot,
        ..
    }) = cycle_scene()
    else {
        return;
    };
    let scale = world.scale();
    let centres = spot_centres(plot);
    let mut sequence: Vec<usize> = Vec::new();
    let mut current_spot: Option<u8> = None;
    let mut carry_at_spot_start = 0i64;
    let mut transitions = 0u32;
    for _ in 0..4_000 {
        world.step().expect("stepping");
        let Some(entity) = world.entity(farmer) else {
            break;
        };
        if matches!(entity.task, Task::Return { .. }) {
            break;
        }
        if on_farm(&world, farmer, farm)
            && let Some(zone) = spot_zone(entity.position, &centres, scale / 6)
            && sequence.last() != Some(&zone)
        {
            sequence.push(zone);
        }
        // **Exactly two whole food per spot** (ADR 0035: roughly 1–2, pinned at 2): the
        // carry delta between spot-index changes is the switch threshold read straight off
        // the task — 1 or 3 would move every transition's delta with it.
        if let Task::Gather { spot, .. } = entity.task {
            match current_spot {
                None => {
                    current_spot = Some(spot);
                    carry_at_spot_start = entity.carry.raw();
                }
                Some(at) if at != spot => {
                    assert_eq!(
                        entity.carry.raw() - carry_at_spot_start,
                        2 * scale,
                        "spot {at} yielded {} whole food before the switch to spot {spot}, want exactly 2",
                        (entity.carry.raw() - carry_at_spot_start) / scale
                    );
                    transitions += 1;
                    current_spot = Some(spot);
                    carry_at_spot_start = entity.carry.raw();
                }
                _ => {}
            }
        }
    }
    assert!(
        transitions >= 2,
        "the switch must fire at least twice in a fill; fired {transitions} times"
    );
    assert!(
        sequence.len() >= 4 && sequence[..4] == [0, 1, 2, 0],
        "the farmer must visit the spots in loop order 1->2->3->1; visited {sequence:?}"
    );
}

/// **Taking is paused between spots** (ADR 0035 invariant 4): every tick the carry grows, the
/// farmer stood at a spot the tick before — never mid-walk between spots.
#[test]
fn a_farmer_takes_nothing_while_walking_between_spots() {
    let Some(CycleScene {
        mut world,
        farm,
        farmer,
        plot,
        ..
    }) = cycle_scene()
    else {
        return;
    };
    let scale = world.scale();
    let centres = spot_centres(plot);
    let tol = scale / 10;
    let mut previous_carry = 0i64;
    let mut previous_pos: Option<(Fixed, Fixed)> = None;
    let mut increases = 0u32;
    let mut has_taken = false;
    // Between-spots state: armed only by moving outside every spot zone after a take, and
    // consumed (cleared) by the next take — so the entry walk alone, or a man who never
    // leaves his first spot, cannot satisfy the final assert.
    let mut between_spots = false;
    let mut took_after_walking = false;
    for _ in 0..4_000 {
        world.step().expect("stepping");
        let Some(entity) = world.entity(farmer) else {
            break;
        };
        if matches!(entity.task, Task::Return { .. }) {
            break;
        }
        let carry = entity.carry.raw();
        if carry > previous_carry {
            increases += 1;
            if between_spots {
                took_after_walking = true;
            }
            between_spots = false;
            has_taken = true;
            let from = previous_pos.expect("a tick before the first take");
            assert!(
                centres
                    .iter()
                    .any(|(cx, cy)| (from.0.raw() - cx).abs() <= tol
                        && (from.1.raw() - cy).abs() <= tol),
                "the carry grew while the farmer stood at {from:?}, which is no work spot in {centres:?}"
            );
        }
        let in_zone = centres.iter().any(|(cx, cy)| {
            (entity.position.0.raw() - cx).abs() <= tol
                && (entity.position.1.raw() - cy).abs() <= tol
        });
        if !in_zone
            && has_taken
            && on_farm(&world, farmer, farm)
            && previous_pos.is_some_and(|before| before != entity.position)
        {
            between_spots = true;
        }
        previous_carry = carry;
        previous_pos = Some(entity.position);
    }
    assert!(
        increases >= 3,
        "the farmer took at spots: {increases} whole units"
    );
    assert!(
        took_after_walking,
        "and he walked between spots between the takes"
    );
}

/// **The farmer never leaves the plot while working it** (ADR 0035 invariant 4): once he has
/// taken at a spot, his whole body stays inside the footprint for as long as the gather order
/// on this farm lasts — entry walk and drop-off trip are not the cycle and are not judged.
#[test]
fn a_farmer_never_leaves_the_plot_while_working_it() {
    let Some(CycleScene {
        mut world,
        farm,
        farmer,
        plot,
        ..
    }) = cycle_scene()
    else {
        return;
    };
    let (l, t, r, b) = plot;
    let mut previous_carry = 0i64;
    let mut has_taken = false;
    for _ in 0..4_000 {
        world.step().expect("stepping");
        let Some(entity) = world.entity(farmer) else {
            break;
        };
        if matches!(entity.task, Task::Return { .. }) {
            break;
        }
        if entity.carry.raw() > previous_carry {
            has_taken = true;
        }
        previous_carry = entity.carry.raw();
        if has_taken && on_farm(&world, farmer, farm) {
            let radius = world.body_radius_of(farmer);
            let (x, y) = (entity.position.0.raw(), entity.position.1.raw());
            assert!(
                x - l >= radius && r - x >= radius && y - t >= radius && b - y >= radius,
                "the farmer's body crossed the plot edge at ({x}, {y}) in plot {plot:?} radius {radius}"
            );
        }
    }
    assert!(has_taken, "the farmer took from the farm at least once");
}

/// **A full carry breaks the loop, and the return resumes it at the same spot** (ADR 0035
/// invariant 4): the spot he filled at is the first spot he works after the drop-off, and the
/// cycle then steps on to the next.
#[test]
fn a_full_carry_breaks_the_loop_and_the_return_resumes_it_at_the_same_spot() {
    let Some(CycleScene {
        mut world,
        farm,
        farmer,
        plot,
        ..
    }) = cycle_scene()
    else {
        return;
    };
    let scale = world.scale();
    let centres = spot_centres(plot);
    let mut last_zone: Option<usize> = None;
    let mut last_zone_at_fill: Option<usize> = None;
    let mut saw_return = false;
    let mut saw_deposit = false;
    let mut resumed_zone: Option<usize> = None;
    let mut next_zone: Option<usize> = None;
    let mut carry_after_return = 0i64;
    for _ in 0..8_000 {
        world.step().expect("stepping");
        let Some(entity) = world.entity(farmer) else {
            break;
        };
        let carry = entity.carry.raw();
        if matches!(entity.task, Task::Return { .. }) {
            saw_return = true;
            last_zone_at_fill = last_zone;
            continue;
        }
        if saw_return && carry == 0 {
            saw_deposit = true;
        }
        if on_farm(&world, farmer, farm) {
            if let Some(zone) = spot_zone(entity.position, &centres, scale / 6) {
                if !saw_deposit {
                    last_zone = Some(zone);
                } else if resumed_zone.is_none() {
                    resumed_zone = Some(zone);
                } else if next_zone.is_none() && Some(zone) != resumed_zone {
                    next_zone = Some(zone);
                }
            }
            if saw_deposit {
                carry_after_return = carry;
            }
        }
        if next_zone.is_some() && carry_after_return > 0 {
            break;
        }
    }
    assert!(saw_return, "the farmer filled his carry and headed home");
    assert!(saw_deposit, "and banked the load at the drop site");
    assert_eq!(
        resumed_zone, last_zone_at_fill,
        "the return resumes the cycle at the spot he filled at"
    );
    assert_eq!(
        next_zone,
        resumed_zone.map(|zone| (zone + 1) % 3),
        "and the cycle steps on from there"
    );
    assert!(
        carry_after_return > 0,
        "and he is taking again after the return"
    );
}

/// A tree standing on `tile` (absolute tiles), spawned at the tile's centre — D172's
/// convention, and the only placement whose grown box is the tile's own.
fn a_tree(world: &mut World, tile: (u16, u16)) -> EntityId {
    let wood = world.slot_of("wood").expect("a wood column");
    let id = EntityId(next_id(world));
    world
        .submit_checked(Command::Spawn {
            id,
            player: 0,
            kind: EntityKind::Resource(wood),
            unit: None,
            position: world.tile_centre(tile),
            speed: Fixed::ZERO,
            hp: 20,
            amount: 100,
        })
        .expect("a tree");
    world.step().expect("the tree lands");
    id
}

/// **The fixture cannot silently degenerate into clear ground** (finding 5): the diagram
/// spot must lie inside the tree tile's grown box (tile half + farmer radius), or the
/// planner could simply walk onto the spot and the obstruction would exercise nothing.
fn assert_spot_inside_tree_grown_box(scene: &CycleScene, tree: EntityId, spot: usize) {
    let scale = scene.world.scale();
    let tree_at = scene.world.entity(tree).expect("the tree").position;
    let (sx, sy) = spot_centres(scene.plot)[spot];
    let grown = scale / 2 + scene.world.body_radius_of(scene.farmer);
    assert!(
        (sx - tree_at.0.raw()).abs() <= grown && (sy - tree_at.1.raw()).abs() <= grown,
        "spot {spot} at ({sx}, {sy}) is outside the tree's grown box (tree at {tree_at:?}, grown {grown}): \
         the fixture has degenerated into clear ground"
    );
}

/// A farm on clear ground with obstructions planted before the farmer is ordered onto it:
/// `trees` are tile offsets from the plot anchor, and `blocker_spot` parks an idle villager
/// standing exactly on that work spot. The farmer himself spawns on the plot's south-middle
/// tile, clear of the spots.
fn obstructed_scene(trees: &[(u16, u16)], blocker_spot: Option<usize>) -> Option<CycleScene> {
    let mut world = fresh()?;
    let (x, y) = clear_ground(&world);
    let farm = a_farm(&mut world, (x, y), 175);
    let scale = world.scale();
    let plot = (x * scale, y * scale, (x + 3) * scale, (y + 3) * scale);
    let mut planted = Vec::new();
    for &(dx, dy) in trees {
        planted.push(a_tree(
            &mut world,
            (
                u16::try_from(x + i64::from(dx)).expect("in range"),
                u16::try_from(y + i64::from(dy)).expect("in range"),
            ),
        ));
    }
    if let Some(spot) = blocker_spot {
        let (sx, sy) = spot_centres(plot)[spot];
        world
            .submit_checked(Command::Spawn {
                id: EntityId(next_id(&world)),
                player: 1,
                kind: EntityKind::Unit,
                unit: world.role_unit("villager"),
                position: (Fixed::from_raw(sx), Fixed::from_raw(sy)),
                speed: Fixed::ZERO,
                hp: 25,
                amount: 0,
            })
            .expect("a man standing on the spot");
        world.step().expect("the stander lands");
    }
    let farmer = EntityId(next_id(&world));
    world
        .submit_checked(Command::Spawn {
            id: farmer,
            player: 1,
            kind: EntityKind::Unit,
            unit: world.role_unit("villager"),
            position: (
                Fixed::from_raw((x + 1) * scale + scale / 2),
                Fixed::from_raw((y + 2) * scale + scale / 2),
            ),
            speed: Fixed::from_raw(scale * 8 / 10),
            hp: 25,
            amount: 0,
        })
        .expect("a farmer in the plot");
    world.step().expect("the farmer lands");
    world
        .submit_checked(Command::Gather {
            villager: farmer,
            node: farm,
        })
        .expect("a gather order on the farm");
    Some(CycleScene {
        world,
        farm,
        farmer,
        plot,
        trees: planted,
    })
}

/// Run until the first full carry (or the budget), recording the stance of every unit taken,
/// in order, and whether the carry ever grew while the farmer stood more than one step from
/// his stance — mid-walk between spots. (The final approach step lands on the stance on the
/// grant tick itself, so one step of tolerance is the honest bound; walking between spots
/// is hundreds of steps of travel.)
fn observe_takes(
    world: &mut World,
    farmer: EntityId,
    ticks: u32,
) -> (Vec<usize>, Vec<(i64, i64)>, bool) {
    let mut spots: Vec<usize> = Vec::new();
    let mut stances: Vec<(i64, i64)> = Vec::new();
    let mut grew_while_walking = false;
    let mut previous_carry = 0i64;
    let mut previous_pos: Option<(Fixed, Fixed)> = None;
    // The stance and spot as of the previous tick: a grant that completes a spot advances
    // the task (and its stance) on the same tick, so the current values are the next spot's.
    let mut previous_stance = (Fixed::ZERO, Fixed::ZERO);
    let mut previous_spot: Option<usize> = None;
    for _ in 0..ticks {
        world.step().expect("stepping");
        let Some(entity) = world.entity(farmer) else {
            break;
        };
        if matches!(entity.task, Task::Return { .. }) {
            break;
        }
        let carry = entity.carry.raw();
        if carry > previous_carry {
            let step = entity.speed.raw() / i64::from(world.tick_rate_hz().max(1));
            let near_stance = previous_stance != (Fixed::ZERO, Fixed::ZERO)
                && previous_pos.is_some_and(|before| {
                    let dx = before.0.raw() - previous_stance.0.raw();
                    let dy = before.1.raw() - previous_stance.1.raw();
                    dx * dx + dy * dy <= step * step
                });
            if !near_stance {
                grew_while_walking = true;
            }
            if let Some(spot) = previous_spot
                && spots.last() != Some(&spot)
            {
                spots.push(spot);
            }
            let at = (previous_stance.0.raw(), previous_stance.1.raw());
            if stances.last() != Some(&at) {
                stances.push(at);
            }
        }
        previous_carry = carry;
        previous_pos = Some(entity.position);
        let (spot_now, stance_now) = match entity.task {
            Task::Gather { spot, stance, .. } => (Some(usize::from(spot)), stance),
            _ => (None, (Fixed::ZERO, Fixed::ZERO)),
        };
        previous_spot = spot_now;
        previous_stance = stance_now;
    }
    (spots, stances, grew_while_walking)
}

/// **A spot whose own tile holds a tree is still worked** (finding 1a): the diagram spot sits
/// inside the tree tile's grown box, so the planner can only certify a stance beside it — the
/// farmer must till there and cycle on, never stall at the grown boundary.
#[test]
fn a_farmer_tills_at_a_spot_whose_own_tile_holds_a_tree() {
    // Stop 1's point falls in tile offset (1,1).
    let Some(scene) = obstructed_scene(&[(1, 1)], None) else {
        return;
    };
    assert_spot_inside_tree_grown_box(&scene, scene.trees[0], 0);
    let CycleScene {
        mut world, farmer, ..
    } = scene;
    let (spots, stances, grew_while_walking) = observe_takes(&mut world, farmer, 6_000);
    assert!(
        !grew_while_walking,
        "the carry grew more than a step from his stance, walking between spots: {stances:?}"
    );
    assert!(
        spots.len() >= 4 && spots[..4] == [0, 1, 2, 0],
        "the farmer must till at successive spots and loop back to the first; spots {spots:?} at stances {stances:?}"
    );
}

/// **A spot beside a tree in the adjacent tile is still worked** (finding 1b): the spot falls
/// inside the neighbouring tree tile's grown box even though its own tile is clear.
#[test]
fn a_farmer_tills_at_a_spot_beside_a_tree_in_the_adjacent_tile() {
    // The tile north of Stop 1's tile.
    let Some(scene) = obstructed_scene(&[(1, 0)], None) else {
        return;
    };
    assert_spot_inside_tree_grown_box(&scene, scene.trees[0], 0);
    let CycleScene {
        mut world, farmer, ..
    } = scene;
    let (spots, stances, grew_while_walking) = observe_takes(&mut world, farmer, 6_000);
    assert!(
        !grew_while_walking,
        "the carry grew more than a step from his stance, walking between spots: {stances:?}"
    );
    assert!(
        spots.len() >= 4 && spots[..4] == [0, 1, 2, 0],
        "the farmer must till at successive spots and loop back to the first; spots {spots:?} at stances {stances:?}"
    );
}

/// **A spot with a man standing on it is worked from beside him** (finding 1c): the stance the
/// planner certifies is beside the stander, and the farmer tills there and cycles on.
#[test]
fn a_farmer_tills_beside_a_man_standing_on_his_spot() {
    let Some(CycleScene {
        mut world,
        farm: _,
        farmer,
        ..
    }) = obstructed_scene(&[], Some(0))
    else {
        return;
    };
    let (spots, stances, grew_while_walking) = observe_takes(&mut world, farmer, 6_000);
    assert!(
        !grew_while_walking,
        "the carry grew more than a step from his stance, walking between spots: {stances:?}"
    );
    assert!(
        spots.len() >= 4 && spots[..4] == [0, 1, 2, 0],
        "the farmer must till at successive spots and loop back to the first; spots {spots:?} at stances {stances:?}"
    );
}

/// **The next spot, with a man standing on it when the step to it is planned, is worked from
/// beside him** (finding 1d): the between-spot walk is planted at the advance, so the same
/// certified-stance question arrives mid-cycle, not only at the order.
#[test]
fn a_farmer_steps_to_a_spot_a_man_is_standing_on() {
    let Some(CycleScene {
        mut world,
        farm: _,
        farmer,
        ..
    }) = obstructed_scene(&[], Some(1))
    else {
        return;
    };
    let (spots, stances, grew_while_walking) = observe_takes(&mut world, farmer, 6_000);
    assert!(
        !grew_while_walking,
        "the carry grew more than a step from his stance, walking between spots: {stances:?}"
    );
    assert!(
        spots.len() >= 4 && spots[..4] == [0, 1, 2, 0],
        "the farmer must till at successive spots and loop back to the first; spots {spots:?} at stances {stances:?}"
    );
}

/// **A spent farm with no free seat idles instead of waiting on it.**
/// The all-held wait is for a node that still holds work: a plot with no
/// food left is done, and the engine's answer is the take arm's — look for
/// the next plot of the same role, and where there is none, finish so the
/// idleness is visible. Waiting with an order on an empty square would hide
/// the farmer from the AI that re-tasks idlers.
///
/// Written before the change (SPEC §11, D7): without the spent-node guard
/// the arrival waits on the husk for the rest of the match.
#[test]
fn a_spent_farm_with_no_free_seat_idles() {
    let Some(mut world) = fresh() else {
        return;
    };
    let scale = world.scale();
    let (x, y) = clear_ground(&world);
    let farm = a_farm(&mut world, (x, y), 0);
    // Idle standers on a tight ring hold every arrival face without counting
    // against any order-time cap (the same shape as the tree pins).
    for i in 0..16u32 {
        let angle = f64::from(i) / 16.0 * std::f64::consts::TAU;
        let dx = (angle.cos() * 0.45 * scale as f64) as i64;
        let dy = (angle.sin() * 0.45 * scale as f64) as i64;
        let id = EntityId(
            world
                .entities()
                .iter()
                .map(|entity| entity.id.0)
                .max()
                .unwrap_or(0)
                + 1,
        );
        world
            .submit_checked(Command::Spawn {
                id,
                player: 1,
                kind: EntityKind::Unit,
                unit: world.role_unit("villager"),
                position: (
                    Fixed::from_raw(x * scale + scale / 2 + dx),
                    Fixed::from_raw(y * scale + scale / 2 + dy),
                ),
                speed: Fixed::from_raw(scale * 8 / 10),
                hp: 25,
                amount: 0,
            })
            .expect("a stander on clear ground");
        world.step().expect("the stander lands");
    }
    let newcomer = a_villager(&mut world, (x + 3, y + 3));
    world
        .submit_checked(Command::Gather {
            villager: newcomer,
            node: farm,
        })
        .expect("a gather order onto a spent farm");
    // The plot is done: the farmer finishes (Idle) instead of standing on it
    // with an order, and he never takes from an empty square.
    let mut idled = false;
    let mut last = world
        .position(newcomer)
        .map(|here| (here.0.raw(), here.1.raw()));
    let mut biggest_step = 0i64;
    for _ in 0..1_000 {
        world.step().expect("stepping");
        if let Some(here) = world.position(newcomer) {
            let (hx, hy) = (here.0.raw(), here.1.raw());
            if let Some((wx, wy)) = last {
                biggest_step = biggest_step.max((hx - wx).abs().max((hy - wy).abs()));
            }
            last = Some((hx, hy));
        }
        if world
            .entity(newcomer)
            .is_none_or(|entity| matches!(entity.task, Task::Idle))
        {
            idled = true;
            break;
        }
        let taking = world.entity(newcomer).is_some_and(
            |entity| matches!(entity.task, Task::Gather { progress, .. } if progress.raw() > 0),
        );
        assert!(
            !taking,
            "the newcomer took from a spent farm while waiting on it"
        );
    }
    assert!(
        idled,
        "a farmer sent to a spent farm with no free seat never finished: {:?}",
        world.entity(newcomer).map(|entity| entity.task)
    );
    // No seat opened for him: a placement teleports further in one tick than
    // any walk (0.8 tiles/s is 800 raw at this scale), so a big step means the
    // pin judged the seat path instead of the wait it was cut for.
    assert!(
        biggest_step <= 1_000,
        "the newcomer was seated (a {biggest_step}-raw step in one tick), so every face was not held after all"
    );
}

/// **A farmer walled out of his plot never takes from outside it** (ADR 0035
/// invariants 2+4): a closed palisade ring round the 3x3 plot makes the plot
/// unreachable to enter, but the planner's certified end stops beside the ring
/// — within the 2-tile reach gate, so the order is taken. The stance recorded
/// from that end is the certified point outside the ring (settle is asked of
/// ground he can stand on); the take gate in `decide` — settled *and* his
/// whole body inside the plot — is what must not license taking there. He
/// settles at the ring, stands there, and planning goes flat (the churn and
/// stationarity pins below), instead of pressing an unreachable in-plot
/// stance and re-planning — or oscillating stance<->anchor — for ever.
#[test]
fn a_farmer_walled_out_of_his_plot_never_takes_from_outside_the_plot() {
    let Some(mut world) = fresh() else {
        return;
    };
    // Clear ground for the plot, its one-tile wall ring, and the farmer's
    // approach tile south of the ring.
    let (x, y) = (40..60i64)
        .find_map(|yy| {
            (40..60i64).find_map(|xx| {
                ((xx - 2)..=(xx + 5))
                    .all(|tx| {
                        ((yy - 2)..=(yy + 5)).all(|ty| {
                            world.is_free_ground(
                                u16::try_from(tx).expect("in range"),
                                u16::try_from(ty).expect("in range"),
                            )
                        })
                    })
                    .then_some((xx, yy))
            })
        })
        .expect("clear ground for a walled plot");
    let scale = world.scale();
    let farm = a_farm(&mut world, (x, y), 175);
    let wall = world.role_unit("palisade_wall").expect("a palisade role");
    // Queued spawns are not landed yet, so `next_id` would hand every segment
    // the same id: count up locally instead.
    let mut next_wall_id = next_id(&world);
    for dy in -1..=3i64 {
        for dx in -1..=3i64 {
            if dx != -1 && dx != 3 && dy != -1 && dy != 3 {
                continue;
            }
            let wall_id = next_wall_id;
            next_wall_id += 1;
            world
                .submit_checked(Command::Spawn {
                    id: EntityId(wall_id),
                    player: 1,
                    kind: EntityKind::Building,
                    unit: Some(wall),
                    position: (
                        Fixed::from_raw((x + dx) * scale),
                        Fixed::from_raw((y + dy) * scale),
                    ),
                    speed: Fixed::ZERO,
                    hp: 9_900,
                    amount: 0,
                })
                .expect("a wall segment round the plot");
        }
    }
    world.step().expect("the ring lands");
    let farmer = a_villager(&mut world, (x + 1, y + 5));
    world
        .submit_checked(Command::Gather {
            villager: farmer,
            node: farm,
        })
        .expect("the certified end beside the ring is within the 2-tile reach gate");
    let plot = (x * scale, y * scale, (x + 3) * scale, (y + 3) * scale);
    let farm_before = world.entity(farm).expect("the plot").amount.raw();
    // **Churn pin**: he reaches the ring within the first ticks and then either
    // presses on and keeps re-planning (measured on the pre-fix code: 100 plans
    // in ticks 1500..3000, `routes_planned` at the public seam) or settles once
    // at the certified end outside and plans no more. The second half must be flat.
    let mut plans_at_half = None;
    // **Stationarity pin**: flat planning is not enough — settled outside the
    // plot he must also *stand* at the certified end. Record where he stands
    // at the midpoint and every later tick he is anywhere else (the round-1
    // code oscillated stance -> anchor -> stance, 800 raw a tick).
    let mut pos_at_half: Option<(i64, i64)> = None;
    let mut moved_ticks = 0u32;
    let mut first_away: Option<(i64, i64)> = None;
    let mut first_away_tick = 0u32;
    for tick in 0..3_000 {
        world.step().expect("stepping");
        let Some(entity) = world.entity(farmer) else {
            break;
        };
        let (px, py) = (entity.position.0.raw(), entity.position.1.raw());
        let inside = px >= plot.0 && px < plot.2 && py >= plot.1 && py < plot.3;
        assert!(
            inside || entity.carry.raw() == 0,
            "tick {tick}: the farmer took from outside the plot at ({px}, {py}) \
             (plot {plot:?}, carry {}): the take gate let a man settled outside \
             the footprint take",
            entity.carry.raw()
        );
        if tick == 1_500 {
            plans_at_half = Some(world.routes_planned());
            pos_at_half = Some((px, py));
        } else if tick > 1_500 && pos_at_half.is_some_and(|at_half| at_half != (px, py)) {
            moved_ticks += 1;
            if first_away.is_none() {
                first_away = Some((px, py));
                first_away_tick = tick;
            }
        }
    }
    let plans_half = plans_at_half.expect("the run passed its midpoint");
    let plans_growth = world.routes_planned() - plans_half;
    assert!(
        plans_growth <= 10,
        "planning did not go flat after the walled-out farmer settled: \
         {plans_growth} plans in ticks 1500..3000 (repaths total {}): \
         he is pressing the ring and re-planning instead of standing at \
         the certified end outside the plot",
        world.repaths()
    );
    assert_eq!(
        world.entity(farm).expect("the plot").amount.raw(),
        farm_before,
        "a farmer who never entered the plot took food out of it"
    );
    assert_eq!(
        world.entity(farmer).map(|entity| entity.carry.raw()),
        Some(0),
        "the walled-out farmer's carry stayed empty while he stood settled at the ring"
    );
    assert_eq!(
        moved_ticks, 0,
        "the settled-outside farmer did not stand at his stance: at \
         {pos_at_half:?} at tick 1500, then away from it on {moved_ticks} of \
         ticks 1501..3000 (first away to {first_away:?} at tick \
         {first_away_tick}) — he steps toward the anchor and back instead of \
         standing settled with the gate closed"
    );
    assert!(
        matches!(
            world.entity(farmer).map(|entity| entity.task),
            Some(Task::Gather { .. })
        ),
        "the walled-out farmer's task at the end is not still Gather: {:?}",
        world.entity(farmer).map(|entity| entity.task)
    );
}

/// **A farmer already on the anchor tile still gets his planted route to Stop 1**
/// (ADR 0035 invariant 4): the farm check precedes the same-tile shortcut in
/// `gather_route`, so ordering him spends a plan (read at `routes_planned`, the
/// public seam the picker-cost pins use) instead of an empty route — and he
/// walks to Stop 1 and takes there.
#[test]
fn a_farmer_on_the_anchor_tile_is_planned_to_stop_1() {
    let Some(mut world) = fresh() else {
        return;
    };
    let (x, y) = clear_ground(&world);
    let scale = world.scale();
    let farm = a_farm(&mut world, (x, y), 175);
    let farmer = EntityId(next_id(&world));
    world
        .submit_checked(Command::Spawn {
            id: farmer,
            player: 1,
            kind: EntityKind::Unit,
            unit: world.role_unit("villager"),
            // Inside the anchor tile (the plot's north-west tile), a quarter-tile
            // in from its corner — the same tile `tile_of(farm position)` names.
            position: (
                Fixed::from_raw(x * scale + scale / 4),
                Fixed::from_raw(y * scale + scale / 4),
            ),
            speed: Fixed::from_raw(scale * 8 / 10),
            hp: 25,
            amount: 0,
        })
        .expect("a farmer on the anchor tile");
    world.step().expect("the farmer lands");
    let before = world.routes_planned();
    world
        .submit_checked(Command::Gather {
            villager: farmer,
            node: farm,
        })
        .expect("a gather order from the anchor tile");
    world.step().expect("the order lands");
    let spent = world.routes_planned() - before;
    assert!(
        spent >= 1,
        "ordering a farmer on the anchor tile spent {spent} plans: the same-tile \
         shortcut answered before the farm branch, so no route to Stop 1 was planted"
    );
    let mut took = false;
    for _ in 0..1_000 {
        world.step().expect("stepping");
        if world
            .entity(farmer)
            .is_some_and(|entity| entity.carry.raw() > 0)
        {
            took = true;
            break;
        }
    }
    assert!(took, "the anchor-tile farmer walked to Stop 1 and took");
}

/// **A farmer already standing at Stop 1 still works it**: planning from the
/// spot to itself is a sane (empty) route, and the recorded stance is the
/// diagram spot the empty route falls back to.
#[test]
fn a_farmer_already_at_stop_1_works_it() {
    let Some(mut world) = fresh() else {
        return;
    };
    let (x, y) = clear_ground(&world);
    let scale = world.scale();
    let farm = a_farm(&mut world, (x, y), 175);
    let plot = (x * scale, y * scale, (x + 3) * scale, (y + 3) * scale);
    let (sx, sy) = spot_centres(plot)[0];
    let farmer = EntityId(next_id(&world));
    world
        .submit_checked(Command::Spawn {
            id: farmer,
            player: 1,
            kind: EntityKind::Unit,
            unit: world.role_unit("villager"),
            position: (Fixed::from_raw(sx), Fixed::from_raw(sy)),
            speed: Fixed::from_raw(scale * 8 / 10),
            hp: 25,
            amount: 0,
        })
        .expect("a farmer at Stop 1");
    world.step().expect("the farmer lands");
    world
        .submit_checked(Command::Gather {
            villager: farmer,
            node: farm,
        })
        .expect("a gather order at Stop 1");
    world.step().expect("the order lands");
    assert!(
        matches!(
            world.entity(farmer).map(|entity| entity.task),
            Some(Task::Gather { stance, spot: 0, .. }) if stance == (Fixed::from_raw(sx), Fixed::from_raw(sy))
        ),
        "the stance at Stop 1 is the diagram spot: {:?}",
        world.entity(farmer).map(|entity| entity.task)
    );
    let mut took = false;
    for _ in 0..1_000 {
        world.step().expect("stepping");
        if world
            .entity(farmer)
            .is_some_and(|entity| entity.carry.raw() > 0)
        {
            took = true;
            break;
        }
    }
    assert!(took, "the farmer at Stop 1 took without needing a route");
}

/// **A settled farmer does not step to his stance on the grant tick** (owner,
/// 2026-12-19, villager 152 in `saves/save.state`): settled is within one
/// step of the recorded stance, so taking starts while the route's last
/// point (the stance) is still unspent. While he works the spot his
/// position must not change at all — in particular not on the tick his
/// first whole food is granted at that spot, when the kept progress
/// fraction resets to zero and only the stale route tail is left to walk.
/// The spot must still advance after 2 food (ADR 0035 invariant 4).
#[test]
fn a_settled_farmer_does_not_step_on_his_first_grant_at_a_spot() {
    let Some(CycleScene {
        mut world,
        farm: _,
        farmer,
        ..
    }) = cycle_scene()
    else {
        return;
    };
    // (position, spot) as of the tick he was first within one step of his stance.
    let mut settled: Option<((Fixed, Fixed), u8, u64)> = None;
    let mut saw_first_grant = false;
    let mut advanced = false;
    for tick in 0..4_000u64 {
        world.step().expect("stepping");
        let Some(entity) = world.entity(farmer) else {
            break;
        };
        if matches!(entity.task, Task::Return { .. }) {
            break;
        }
        let Task::Gather { spot, stance, .. } = entity.task else {
            continue;
        };
        let step = entity.speed.raw() / i64::from(world.tick_rate_hz().max(1));
        let aim = if stance != (Fixed::ZERO, Fixed::ZERO) {
            stance
        } else {
            continue;
        };
        let dx = entity.position.0.raw() - aim.0.raw();
        let dy = entity.position.1.raw() - aim.1.raw();
        let within_step = dx * dx + dy * dy <= step * step;
        if settled.is_none() && within_step {
            settled = Some((entity.position, spot, world.tick()));
        }
        if entity.carry.raw() > 0 {
            saw_first_grant = true;
        }
        if let Some((at, settle_spot, settle_tick)) = settled {
            if spot != settle_spot {
                // The spot advanced on granted food: the walk to the next
                // spot begins here, and movement is owed from here on.
                advanced = true;
                break;
            }
            assert_eq!(
                entity.position,
                at,
                "the settled farmer moved at spot {settle_spot}: settled at {at:?} \
                 (tick {settle_tick}), at tick {tick} he stands at {:?} with carry {} \
                 — one step toward his stance on the tick his kept progress reset",
                entity.position,
                entity.carry.raw() / world.scale()
            );
        }
    }
    let (at, settle_spot, settle_tick) = settled.expect("the farmer settled at a spot");
    assert!(
        saw_first_grant,
        "the farmer took a first whole food at spot {settle_spot} (settled {at:?} at tick {settle_tick})"
    );
    assert!(
        advanced,
        "the spot advanced after 2 food at spot {settle_spot} (settled {at:?} at tick {settle_tick})"
    );
}
