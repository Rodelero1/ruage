//! **Tier refinement crosses outside bodies** (DE-pathfinding Task 3).
//!
//! The HD rule being pinned: `FUN_007eeda0` expands the cell to its tile span
//! and scans tile by tile along the direction of travel, taking the first tile
//! where the direction is passable — and passable consults the non-ignore
//! objects on the tile (`FUN_00801a20`: free only when every body there is in
//! the ignore list). The old `Levels::refine` interpolated the crossing by
//! geometry alone, so it could land inside a body (`docs/divergence-register.md`
//! §1, D350). The tier is gone (New Way `aafb740`); the geometric solver
//! consults bodies by construction, so this file pins the crossing-point half
//! of that contract — Task 2's `segment_blocked_by_body_reroutes` pins the
//! leg half.

use ruage_fixed::Fixed;
use ruage_sim::{Clear, Ground, verify_path};

const SCALE: i64 = 20_000;

const MAP_16: &str = r#"
schema = 1
[map]
width = 16
height = 16
terrain = [
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
]
[[map.town_center]]
player = 1
x = 1
y = 1
[[map.town_center]]
player = 2
x = 14
y = 14
"#;

fn ground_of(map: &str, name: &str) -> Ground {
    let resources = ruage_data::load_resources_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../config/resources.toml"
        ))
        .expect("config/resources.toml"),
        "resources.toml",
    )
    .expect("resources.toml");
    let map = ruage_data::load_map_str(map, name, &resources).expect("the fixture map loads");
    Ground::from_map(&map)
}

fn centre(x: i64, y: i64) -> (Fixed, Fixed) {
    (
        Fixed::from_raw(x * SCALE + SCALE / 2),
        Fixed::from_raw(y * SCALE + SCALE / 2),
    )
}

/// **The solver's crossing never lands inside a body** (DE-pathfinding Task 3).
///
/// Same corridor as Task 2's segment test: (4,5)->(12,5) with a friend seated
/// at (8,5). The hazard is real in this layout — the straight leg's midpoint
/// is the body's own centre `(170000, 110000)`, strictly inside the grown box
/// (half 4,000 + reach 4,000), which is where the deleted `Levels::refine`
/// put its geometric interpolation (D350). The solver answers waypoints that
/// all stand outside the grown box, and the walked polyline certifies.
#[test]
fn crossing_outside_bodies() {
    let ground = ground_of(MAP_16, "geometry_walkability_16.toml");
    // Friend seated mid-corridor at (8,5): the box the solver must keep clear of.
    let body = Clear {
        at: (8 * SCALE + SCALE / 2, 5 * SCALE + SCALE / 2),
        half: (4_000, 4_000),
        reach: 0,
    };
    // The mover's own reach: the grown box is half + reach per axis (D286).
    const REACH: i64 = 4_000;
    let grown = Clear {
        at: body.at,
        half: body.half,
        reach: body.reach.max(REACH),
    };
    let from = centre(4, 5);
    let to = centre(12, 5);
    // The fixture exercises the defect: the old geometric interpolation lands
    // on the body's own centre. If this stops failing, the layout moved, not
    // the solver.
    let mid = (
        (from.0.raw() + to.0.raw()) / 2,
        (from.1.raw() + to.1.raw()) / 2,
    );
    assert!(
        verify_path(&[mid], std::slice::from_ref(&grown)).is_some(),
        "the straight leg's midpoint {mid:?} must sit inside the grown box, or the fixture no longer exercises the refinement defect"
    );
    let route = ground
        .route_avoiding(SCALE, from, to, REACH, &[body], true)
        .expect("the solver always answers");
    assert_eq!(
        *route.last().unwrap(),
        to,
        "the route round the body still reaches the goal: {route:?}"
    );
    // No waypoint stands inside the body: the crossing points are passable
    // ground, not geometric interpolation.
    let raw: Vec<(i64, i64)> = route
        .iter()
        .map(|point| (point.0.raw(), point.1.raw()))
        .collect();
    assert!(
        verify_path(&raw, std::slice::from_ref(&grown)).is_none(),
        "no waypoint lands inside the seated body: {route:?}"
    );
    // And the walked polyline — entry leg included, mirroring
    // `ground.rs:469-471` (`route_avoiding` strips the standing point,
    // `ground.rs:552-554`) — crosses no grown face either.
    let mut walked: Vec<(i64, i64)> = vec![(from.0.raw(), from.1.raw())];
    walked.extend(raw);
    assert!(
        verify_path(&walked, std::slice::from_ref(&grown)).is_none(),
        "no leg passes through the seated body: {route:?}"
    );
}
