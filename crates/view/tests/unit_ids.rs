//! **Unit ids on demand** (permanent inspect aid, `docs/next-step.md`): with ids on, each visible unit
//! wears its raw decimal id above its body, so "villager 21 behaves this way" can be checked against the
//! picture. With ids off the frame is pixel-identical to `Highlights::default()`, and a building — which
//! has no body to name — gains no label.
//!
//! The expected pixel count for "87" comes from `ruage_view::font::glyph` directly, an independent source
//! from the drawing code, not from re-deriving it the way the renderer does.

use ruage_sim::EntityKind;
use ruage_view::font;
use ruage_view::ui;
use ruage_view::{Camera, EntityView, Highlights, Pose, Snapshot, drawn_at, palette, render_with};

fn unit(id: u32, at: (f32, f32)) -> EntityView {
    EntityView {
        id,
        player: 1,
        kind: EntityKind::Unit,
        unit: Some(83),
        position: at,
        hp_fraction: 1.0,
        pose: Pose::Idle,
        carry: 0,
        construction: None,
        garrison: 0,
        amount: 0,
        hp: 25,
        resource: None,
        pending: 0,
        production: Default::default(),
        stats: None,
        is_husk: false,
        radius: 0.2,
        remembered: false,
        footprint: (1, 1),
        shape: ruage_view::Silhouette::Square,
        mark: ruage_view::Mark::None,
    }
}

fn building(id: u32, at: (f32, f32)) -> EntityView {
    EntityView {
        id,
        player: 1,
        kind: EntityKind::Building,
        unit: Some(109),
        position: at,
        hp_fraction: 1.0,
        pose: Pose::Idle,
        carry: 0,
        construction: None,
        garrison: 0,
        amount: 0,
        hp: 4800,
        resource: None,
        pending: 0,
        production: Default::default(),
        stats: None,
        is_husk: false,
        radius: 0.0,
        remembered: false,
        footprint: (4, 4),
        shape: ruage_view::Silhouette::Dot,
        mark: ruage_view::Mark::None,
    }
}

fn snapshot(entities: Vec<EntityView>) -> Snapshot {
    Snapshot {
        tick: 0,
        player: 1,
        scale: 20_000,
        width: 32,
        height: 32,
        terrain: vec![false; 32 * 32],
        stock: Vec::new(),
        population: 1,
        population_cap: 5,
        outcome: None,
        age: None,
        visible: vec![u64::MAX; 16],
        explored: vec![u64::MAX; 16],
        ring_scale: 1.5,
        entities,
    }
}

fn camera() -> Camera {
    Camera::new((480, 320)).centred_on((10.0, 10.0))
}

/// `HUD_TEXT` pixels in a band above the point `at` is drawn at: wide enough for a multi-digit label,
/// from well above the head down to just above the footing, so the count is the label and nothing else
/// (the body and ground in this band are never drawn in `HUD_TEXT`).
fn hud_text_in_band_above(frame: &ruage_view::Frame, camera: &Camera, at: (f32, f32)) -> u32 {
    let centre = camera.project(drawn_at(at));
    let mut found = 0;
    for dy in -70..=-5 {
        let y = centre.1 + dy;
        if y < 0 || y as u32 >= frame.height {
            continue;
        }
        for dx in -40..=40 {
            let x = centre.0 + dx;
            if x < 0 || x as u32 >= frame.width {
                continue;
            }
            if frame.pixel(x as u32, y as u32) == palette::HUD_TEXT {
                found += 1;
            }
        }
    }
    found
}

/// The set-bit count of the font glyphs for `text` at scale 1, from `font::glyph` itself.
fn glyph_bits(text: &str) -> u32 {
    text.chars()
        .map(|character| {
            font::glyph(character)
                .expect("a digit has a glyph")
                .iter()
                .map(|row| row.count_ones())
                .sum::<u32>()
        })
        .sum()
}

#[test]
fn ids_on_draws_the_units_id_above_it_and_nothing_for_a_building() {
    let snap = snapshot(vec![unit(87, (10.0, 10.0)), building(1, (18.0, 16.0))]);
    let camera = camera();
    let on = render_with(
        &snap,
        &camera,
        &Highlights {
            selected: &[],
            order: None,
            show_ids: true,
        },
    );
    let labelled = hud_text_in_band_above(&on, &camera, (10.0, 10.0));
    assert_eq!(
        labelled,
        glyph_bits("87"),
        "with ids on, the label above unit 87 must be exactly the glyphs for \"87\""
    );

    // A building alone gains no label: ids on is pixel-identical to ids off.
    let building_only = snapshot(vec![building(1, (10.0, 10.0))]);
    let building_on = render_with(
        &building_only,
        &camera,
        &Highlights {
            selected: &[],
            order: None,
            show_ids: true,
        },
    );
    let building_off = render_with(&building_only, &camera, &Highlights::default());
    assert_eq!(
        building_on.pixels, building_off.pixels,
        "a building must gain no label pixels when ids are on"
    );
}

#[test]
fn ids_off_is_pixel_identical_to_the_default() {
    let snap = snapshot(vec![unit(87, (10.0, 10.0)), building(1, (18.0, 16.0))]);
    let camera = camera();
    let off = render_with(
        &snap,
        &camera,
        &Highlights {
            selected: &[],
            order: None,
            show_ids: false,
        },
    );
    let default = render_with(&snap, &camera, &Highlights::default());
    assert_eq!(
        off.pixels, default.pixels,
        "ids off must render pixel-identical to Highlights::default()"
    );
    assert_eq!(
        hud_text_in_band_above(&off, &camera, (10.0, 10.0)),
        0,
        "ids off must draw no label pixels"
    );
}

#[test]
fn the_menu_has_a_unit_ids_row() {
    let (width, height) = (960, 720);
    let rows = ui::menu_rows(width, height);
    assert_eq!(rows.len(), 6, "resume, save, load, unit ids, restart, quit");
    let (x, y, w, h) = rows[3];
    let middle = (x + w as i32 / 2, y + h as i32 / 2);
    assert_eq!(
        ui::menu_at(middle, width, height),
        Some(3),
        "the middle of row 3 must pick the unit-ids row"
    );
}

/// The row must say which way the aid is set: flipping `show_ids` changes only row 3's pixels.
#[test]
fn the_menu_ids_row_says_which_way_it_is_set() {
    let (width, height) = (960, 720);
    let draw = |show_ids: bool| {
        let mut frame = ruage_view::Frame::new(width, height);
        frame.fill_rect(0, 0, width as i32, height as i32, palette::GRASS);
        ui::draw_menu(&mut frame, width, height, None, show_ids);
        frame
    };
    let off = draw(false);
    let on = draw(true);
    let differs = |frame_a: &ruage_view::Frame,
                   frame_b: &ruage_view::Frame,
                   x: i32,
                   y: i32,
                   w: u32,
                   h: u32| {
        let mut found = 0;
        for row in y..y + h as i32 {
            for col in x..x + w as i32 {
                if frame_a.pixel(col as u32, row as u32) != frame_b.pixel(col as u32, row as u32) {
                    found += 1;
                }
            }
        }
        found
    };
    let rows = ui::menu_rows(width, height);
    let (x, y, w, h) = rows[3];
    assert!(
        differs(&off, &on, x, y, w, h) > 0,
        "row 3 must change when the ids state flips"
    );
    for (index, (x, y, w, h)) in rows.iter().enumerate() {
        if index == 3 {
            continue;
        }
        assert_eq!(
            differs(&off, &on, *x, *y, *w, *h),
            0,
            "row {index} must not change when only the ids state flips"
        );
    }
}
