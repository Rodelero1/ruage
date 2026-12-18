//! The presentation boundary: a read-only snapshot of a match, a camera, and a rasteriser.
//!
//! The renderer never touches `World`. It reads a [`Snapshot`], which is a plain description of what a
//! player can see - id, content id, position, health fraction, what it is doing - and a [`Camera`], which
//! is a transform from tiles to pixels. That is the whole reason this crate exists: the simulation cannot
//! learn what a screen is, and an asset pack later replaces the colours with sprites by changing one
//! function, not the game (D17, D55).
//!
//! Floats are allowed here and nowhere near the simulation (D9): pixels are not state.

pub mod font;
pub mod placement;
pub use placement::{Placement, Segment, draw_placement};
pub mod ui;

use ruage_data::{ContentPack, Map};
use ruage_fixed::Fixed;
use ruage_sim::{EntityKind, MatchOutcome, Task, TileVision, World};

/// **Why a save or a load must refuse on pack grounds**, or `None` when it may
/// proceed: the pure half of the window's save slot, so the decision can be
/// pinned without a window.
///
/// The window seeds its world from tables loaded file-by-file at launch, so a
/// session is only this match under the pack that was in force then:
///
/// - the launch pack could not be loaded at all (`launch_error`): the identity
///   this match plays under is unknown, so neither a save stamped with a fresh
///   pack's identity nor a load against one can be trusted;
/// - neither launch pack nor launch error (`None`, `None`): a caller that
///   forgot to capture - fail closed. The window's `launch_pack()` never
///   yields this pair (it always captures one or the other);
/// - the pack changed since launch (`fresh` identity differs from `launch`):
///   the differing parts are named, because "restart the window" is only
///   actionable advice when it says what changed;
/// - the fresh pack carries overrides in force: the window never loaded them,
///   so this match is not playing the pack a session would name.
///
/// Drift is judged before overrides: a changed pack refuses for changing,
/// whatever else it also carries.
#[must_use]
pub fn session_pack_refusal(
    fresh: &ContentPack,
    launch: Option<&ContentPack>,
    launch_error: Option<&str>,
) -> Option<String> {
    if let Some(err) = launch_error {
        return Some(format!(
            "the content pack could not be loaded at launch ({err}); restart the window so \
             the launch pack is known before saving or loading"
        ));
    }
    let Some(launch) = launch else {
        return Some(
            "no launch pack was captured at launch; restart the window so the launch \
             pack is known before saving or loading"
                .to_owned(),
        );
    };
    if fresh.identity() != launch.identity() {
        let differing = fresh.differences(launch);
        let names = if differing.is_empty() {
            "identity".to_owned()
        } else {
            differing.join(", ")
        };
        return Some(format!(
            "the content pack changed since launch ({names}); restart the window to play \
             the changed pack"
        ));
    }
    if !fresh.override_log.is_empty() {
        let overrides = fresh.override_log.join("; ");
        return Some(format!(
            "pack overrides are in force, which the window did not load ({overrides}); \
             this match is not playing the pack a session save names"
        ));
    }
    None
}

/// What a unit is doing, as far as a renderer cares: which animation to play, not which node it is
/// walking to. Derived from the task, never stored (D55).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    Idle,
    Walk,
    Work,
    Attack,
    Die,
    Garrisoned,
    Fly,
}

impl Pose {
    fn of(task: &Task) -> Pose {
        match task {
            Task::Idle => Pose::Idle,
            Task::Move { .. } | Task::Hunt { .. } | Task::Return { .. } => Pose::Walk,
            Task::Gather { .. } | Task::Build { .. } => Pose::Work,
            Task::Attack { .. } => Pose::Attack,
            Task::Garrisoned { .. } => Pose::Garrisoned,
            Task::Fly { .. } => Pose::Fly,
        }
    }
}

/// What a unit is drawn as. **Shapes, not units:** the snapshot asks the simulation which units content calls soldiers
/// (`[metrics] military_roles`) and which are workers (the start villager's family), and only the answer crosses this
/// boundary (D55). A glance then tells a villager from a soldier without any new art.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Silhouette {
    /// A worker: the start villager's family.
    Square,
    /// A soldier, by content's own list.
    Triangle,
    /// Anything else - an animal, a projectile, a unit content says nothing about.
    Dot,
}

/// The **mark** content gives a building's role (item 6): a glyph on the footprint, so a glance says which building is
/// which. The vocabulary belongs to the view - content only says *which* mark a role carries (`[mark] barracks = "sword"`),
/// the same split the palette has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    None,
    Ring,
    Roof,
    Sword,
    Grain,
    Cross,
}

impl Mark {
    /// The mark a content name means. An unknown name is `None` rather than an error: a pack of our own may invent marks
    /// this build cannot draw, and a building drawn plain is better than a load that refuses.
    #[must_use]
    pub fn named(name: &str) -> Mark {
        match name {
            "ring" => Mark::Ring,
            "roof" => Mark::Roof,
            "sword" => Mark::Sword,
            "grain" => Mark::Grain,
            "cross" => Mark::Cross,
            _ => Mark::None,
        }
    }
}

/// One entity, as the screen sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct EntityView {
    pub id: u32,
    pub player: u8,
    pub kind: EntityKind,
    /// The content id this entity is an instance of, when it has one.
    pub unit: Option<u32>,
    /// Position in tiles, continuous: a unit between two tiles is drawn between them.
    pub position: (f32, f32),
    /// 1.0 for a finished thing, a fraction for one being built, zero for a node.
    ///
    /// A **node has no maximum on record** - its `hp` is its health - so this is not a fraction of anything and the panel
    /// must not draw a bar from it. `hp` below is what a node reports.
    pub hp_fraction: f32,
    /// Hit points as they stand. For a unit or a building the fraction above is the readable form; for a node this number
    /// is the only honest one, because nothing stores what a tree started with.
    pub hp: u32,
    pub pose: Pose,
    /// What a worker is carrying, in whole resources.
    pub carry: u32,
    /// How far along a construction is, 0..=1; `None` for anything not being built.
    pub construction: Option<f32>,
    /// How many units are inside, for a building that holds any.
    pub garrison: u32,
    /// What is left in a resource node, in whole resources.
    pub amount: u32,
    /// **Which column `amount` is in**, when this entity holds one: the node's own `Resource(slot)`, or the column content
    /// says a farm fills. `None` for everything that holds nothing. The panel prints the pack's name for it, so the view
    /// never learns what wood is (D17).
    pub resource: Option<usize>,
    /// Units a building is making, the one in progress included; zero for everything else.
    pub pending: usize,
    /// **What this building is making** (D157): the running job with its progress in ticks, and the jobs waiting behind it. The
    /// interface draws a bar from it; the simulation owns the numbers.
    pub production: ruage_sim::Production,
    /// **The numbers the card prints** (owner, 2026-11-04): attack, both armours, range, speed, sight, work rate and carry
    /// capacity, as the owner's own upgrades leave them. `None` for a resource node, which has no unit behind it.
    pub stats: Option<ruage_sim::UnitStats>,
    /// **A spent farm, waiting to be replanted** (D122). A husk is a picture with a lifetime: it holds nothing, blocks nothing
    /// and cannot be worked - but a villager clicked onto it plants a new farm there, which is the one thing it is *for*. The
    /// engine decides what a husk is; the view only asks.
    pub is_husk: bool,
    /// **The body's own circle, in tiles** - the pack's `radius`, the number that decides body-to-body standoff (D117) and now
    /// the size of the ring drawn under a selected unit (D125). The view never invents it: the simulation answers.
    pub radius: f32,
    /// Whether this entity is **remembered** rather than watched: its ground is explored, nothing of the player's can
    /// see it now, and it is still in the picture because a building the player has seen does not disappear. Units are
    /// never remembered - an army does not leave a photograph behind - and the renderer dims what is remembered, because
    /// a memory drawn at full brightness reads as a live building.
    pub remembered: bool,
    /// The tiles this entity occupies, read from the pack's own radii (D76): a town centre is 4x4, a house 2x2,
    /// a villager one. The renderer draws this silhouette, so the screen shows the space the simulation
    /// reserves rather than a square of its own invention.
    pub footprint: (u32, u32),
    /// What to draw a unit as (item 6's silhouette): a worker a square, a soldier a triangle.
    pub shape: Silhouette,
    /// The mark to draw on a building's footprint (item 6's pictogram), from content's `[mark]` table.
    pub mark: Mark,
}

/// Everything a renderer needs, and nothing it could use to change the match.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub tick: u64,
    pub player: u8,
    /// **Engine units per tile.** A click lands on a continuous world position, and turning it into the engine's
    /// fixed-point needs the same scale the simulation uses - the view holds no copy of it otherwise, and a hard-coded
    /// 20,000 here would be a second answer to a question the pack already answers.
    pub scale: i64,
    pub width: u16,
    pub height: u16,
    pub terrain: Vec<bool>,
    /// The player's stockpile, by column, in the pack's order.
    pub stock: Vec<u32>,
    pub population: u32,
    pub population_cap: u32,
    pub outcome: Option<MatchOutcome>,
    /// The age the player has reached, in the pack's words: the bar's middle reads it, and the view never decides it.
    pub age: Option<String>,
    /// Fog: one bit per tile, row-major, of what the player sees *now*.
    pub visible: Vec<u64>,
    /// Fog: one bit per tile, row-major, of what the player has ever seen.
    pub explored: Vec<u64>,
    pub entities: Vec<EntityView>,
    /// **How much larger than the body the selection ring is drawn** (D125, the owner's `k`): `radius * ring_scale`. Content,
    /// because a ring that matches the collision circle exactly reads as cutting through the feet.
    pub ring_scale: f32,
}

impl Snapshot {
    /// Take a read-only picture of a match for one player.
    pub fn of(world: &World, map: &Map, player: u8) -> Snapshot {
        let scale = world.scale();
        let to_tiles = |value: Fixed| value.raw() as f32 / scale as f32;
        let width = map.width;
        let height = map.height;

        // How many units each building holds, counted once: the per-entity scan this replaces was O(n^2) on the
        // frame path (126 entities is 16k comparisons a frame, and a HUD drawing it twice a second makes an army's
        // worth of them). Ordered, because nothing in this project walks a hash map (determinism rule 3).
        let mut inside: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
        for other in world.entities() {
            if let Task::Garrisoned { building } = other.task {
                *inside.entry(building.0).or_default() += 1;
            }
        }

        // One grid for the whole snapshot: the simulation's own record of what this player has ever seen, and the same
        // bits `explored` below is built from. Asking `vision` per entity would scan every tile per entity, and asking
        // it per tile - which this used to do - scans every entity per tile.
        let remembered_ground = world.explored_mask(player);

        // **One card's numbers per (owner, unit), not per entity.** `stats_of` clones the unit's attack and armour lists and
        // resolves four fractional values through their decimal text; asking it once per entity per frame did that 128 times
        // a frame for a handful of distinct units. A snapshot that lasted a frame cannot contain a change to them anyway.
        let mut stats_cache: std::collections::BTreeMap<(u8, u32), Option<ruage_sim::UnitStats>> =
            std::collections::BTreeMap::new();
        let mut entities = Vec::new();
        for entity in world.entities() {
            // A player is not shown what they cannot see: that is the only filter here, and it is the simulation's
            // answer, not the renderer's guess. A **building or a resource node** the player has seen before stays in
            // view as a memory once nothing watches it - the ground under it is still explored - while a unit does not:
            // an army that walks out of sight is gone, which is the whole point of scouting.
            let seen = world.visible_to(player, entity.id);
            let remembered = !seen
                && matches!(entity.kind, EntityKind::Building | EntityKind::Resource(_))
                && explored_at(&remembered_ground, width, scale, entity.position);
            if !seen && !remembered {
                continue;
            }
            let garrison = inside.get(&entity.id.0).copied().unwrap_or(0);
            // **The maximum is the owner's, not the viewer's.** Upgrades that raise health (Loom, Masonry) belong to the
            // player who researched them, so dividing an enemy's hits by *your* maximum reads a full-health enemy as hurt -
            // 25 of 40, once an enemy is selectable at all (2026-11-04, `an_enemy_at_full_health_reads_as_full`). For your
            // own entities the two are the same player.
            let max_hp = match entity.unit {
                Some(unit) => world.max_hp_of(entity.player, unit).unwrap_or(entity.hp),
                None => entity.hp,
            };
            let construction = entity
                .construction
                .map(|c| (c.progress_ticks as f32 / c.total_ticks.max(1) as f32).clamp(0.0, 1.0));
            entities.push(EntityView {
                id: entity.id.0,
                player: entity.player,
                kind: entity.kind,
                unit: entity.unit,
                position: (to_tiles(entity.position.0), to_tiles(entity.position.1)),
                hp_fraction: if max_hp > 0 {
                    (entity.hp as f32 / max_hp as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                },
                pose: Pose::of(&entity.task),
                carry: (entity.carry.raw() / scale) as u32,
                construction,
                garrison,
                amount: (entity.amount.raw() / scale).max(0) as u32,
                resource: world.held_slot(entity.id),
                hp: entity.hp.max(0) as u32,
                pending: world.pending_orders(entity.id),
                production: world.production(entity.id),
                // **The owner's own numbers**, resolved by the simulation: a pack's unit table is not the view's to read,
                // and an enemy's card must show what *their* research produced, not the viewer's (D112).
                stats: entity.unit.and_then(|unit| {
                    *stats_cache
                        .entry((entity.player, unit))
                        .or_insert_with(|| world.stats_of(entity.player, unit))
                }),
                is_husk: world.is_expired_farm_ref(entity),
                radius: world.body_radius_of(entity.id) as f32 / scale as f32,
                footprint: entity
                    .unit
                    .and_then(|unit| world.footprint_of(unit))
                    .unwrap_or((1, 1)),
                shape: match entity.unit {
                    Some(unit) if world.is_military(unit) => Silhouette::Triangle,
                    Some(unit) if world.is_worker(unit) => Silhouette::Square,
                    _ => Silhouette::Dot,
                },
                mark: entity
                    .unit
                    .and_then(|unit| world.mark_name(unit))
                    .map_or(Mark::None, Mark::named),
                remembered,
            });
        }

        // One entry per column **the pack has**, not the engine's ceiling of eight: the HUD draws a swatch per entry, and
        // four swatches for resources this content never heard of is a lie about the game.
        let columns = world.resources().map_or(0, ruage_data::Resources::count);
        let stock = (0..columns).map(|slot| world.stock(player, slot)).collect();
        let explored = world.explored_mask(player);

        Snapshot {
            tick: world.tick(),
            player,
            scale,
            width,
            height,
            terrain: map
                .terrain
                .iter()
                .map(|tile| *tile == ruage_data::Terrain::Forest)
                .collect(),
            stock,
            population: world.population(player),
            population_cap: world.population_cap(player),
            outcome: world.outcome(),
            age: world.age_name(player),
            visible: world.visible_mask(player),
            explored,
            entities,
            ring_scale: world.ring_scale_percent() as f32 / 100.0,
        }
    }

    /// Whether a tile is visible now, remembered, or unknown to this player.
    pub fn tile_vision(&self, x: u16, y: u16) -> TileVision {
        if x >= self.width || y >= self.height {
            return TileVision::Unseen;
        }
        let bit = usize::from(y) * usize::from(self.width) + usize::from(x);
        let set = |grid: &Vec<u64>| {
            grid.get(bit / 64)
                .is_some_and(|word| word & (1u64 << (bit % 64)) != 0)
        };
        if set(&self.visible) {
            TileVision::Visible
        } else if set(&self.explored) {
            TileVision::Explored
        } else {
            TileVision::Unseen
        }
    }
}

/// Tiles to pixels. Flat ground only: this content has no terrain heights, so there is nothing for a
/// projection to shear (D55).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// The top-left corner of the view, in tiles.
    pub origin: (f32, f32),
    /// Pixels per tile, before zoom.
    pub tile_pixels: f32,
    pub zoom: f32,
    pub viewport: (u32, u32),
}

/// **The point a body at `position` is drawn at** (D168): the one conversion between the two frames.
///
/// A tile's diamond is centred on the tile's **point** - `project((x, y))` is the middle of the diamond labelled `(x, y)`, so that tile
/// covers `x - 0.5 .. x + 0.5` on screen. The simulation's tile `(x, y)` covers `x .. x + 1`, and a settled unit stands at its **centre**,
/// `x + 0.5`. Drawn raw, such a position lands on the **corner of four diamonds** - half a tile below and right of the tile the unit is
/// standing in, which is the owner's screenshot of blue squares whose centres sat well inside a building's dark grey. Subtracting half a
/// tile is the whole of the conversion, and it lives here so that a marker, a selection ring, a rubber band and a double-click all agree
/// about where a unit is.
#[must_use]
pub fn drawn_at(position: (f32, f32)) -> (f32, f32) {
    (position.0 - 0.5, position.1 - 0.5)
}

impl Camera {
    /// A camera on the game's own projection: **2:1 isometric**, because that is what the original looks like. A tile is
    /// `tile_pixels` wide and half that high, and tile (1, 0) is down-right from tile (0, 0) while tile (0, 1) is
    /// down-left - the diamond grid of every Age of Empires screen.
    pub fn new(viewport: (u32, u32)) -> Camera {
        Camera {
            origin: (0.0, 0.0),
            tile_pixels: 96.0,
            zoom: 1.0,
            viewport,
        }
    }

    /// Centre the view on a tile. Done in *tile* space, so it holds at every zoom.
    pub fn centred_on(mut self, tile: (f32, f32)) -> Camera {
        self.origin = (tile.0, tile.1);
        self
    }

    fn scale(&self) -> f32 {
        self.tile_pixels * self.zoom
    }

    /// Half a tile's width and height in pixels: the diamond's radii.
    #[must_use]
    pub fn radii(&self) -> (f32, f32) {
        (self.scale() / 2.0, self.scale() / 4.0)
    }

    /// The pixel at the **centre of a tile's diamond**. Off-screen tiles land off-screen, which is the renderer's problem
    /// to clip, not the camera's to hide.
    ///
    /// Note the `+ ry`: the diamond whose *centre* is tile `t` is drawn half a tile below the corner that `(x - y, x + y)`
    /// points at, and `pick` subtracts exactly that offset. Getting this pair out of step is what makes clicks land one
    /// tile off, which is why they are tested together (`crates/view/tests/camera.rs`).
    pub fn project(&self, tile: (f32, f32)) -> (i32, i32) {
        let (rx, ry) = self.radii();
        let (dx, dy) = (tile.0 - self.origin.0, tile.1 - self.origin.1);
        let (w, h) = self.viewport;
        (
            ((w as f32 / 2.0) + (dx - dy) * rx).round() as i32,
            ((h as f32 / 2.0) + (dx + dy) * ry + ry).round() as i32,
        )
    }

    /// The **continuous** tile coordinate under a pixel: `pick` before the rounding.
    ///
    /// A player points at a place, not at the centre of the diamond under the pointer, and the original's movement is free
    /// of tiles (the owner's report; its own asserts print waypoints and goal points as floats). Terrain, resources and
    /// buildings are what the grid is for. An order therefore carries this point (A).
    pub fn pick_point(&self, pixel: (i32, i32)) -> (f32, f32) {
        let (rx, ry) = self.radii();
        let (w, h) = self.viewport;
        let sx = (pixel.0 as f32 - w as f32 / 2.0) / rx;
        let sy = (pixel.1 as f32 - h as f32 / 2.0 - ry) / ry;
        // x - y = sx and x + y = sy, in the **tile** space `project` speaks: a diamond whose centre is tile `t`.
        let (x, y) = (
            (sx + sy) / 2.0 + self.origin.0,
            (sy - sx) / 2.0 + self.origin.1,
        );
        // **This is `project`'s own space** - a tile's diamond centre, which is a world position **minus the half tile** `drawn_at`
        // takes off when it draws. An order must therefore add that half tile back (`world_point`, D273): the first version of the
        // right-click used this value straight as a world point, so every order carried a spot **half a tile up and to the left** of
        // the pixel the player pointed at - measured, the click round trip was **24 pixels** out at `tile_pixels = 96`.
        (x, y)
    }

    /// **The world point under the pointer** (D273): `pick_point` plus the half tile that `drawn_at` removes when it draws a body.
    /// A simulation position and a projected tile differ by exactly `(-0.5, -0.5)`, so an order built from `pick_point` alone
    /// lands half a tile away from the pixel the player clicked.
    #[must_use]
    pub fn world_point(&self, pixel: (i32, i32)) -> (f32, f32) {
        let (x, y) = self.pick_point(pixel);
        (x + 0.5, y + 0.5)
    }

    /// The tile under a pixel: the exact inverse of `project`, so a click lands on the diamond the player sees.
    pub fn pick(&self, pixel: (i32, i32)) -> (i32, i32) {
        let (x, y) = self.pick_point(pixel);
        // **Round, not floor.** `project` puts a tile at the *centre* of its diamond, so a diamond covers the
        // continuous range `tile - 0.5 .. tile + 0.5`; flooring is right only for a projection that puts a tile at
        // its top-left corner, and it sent every click in a diamond's upper-left half one tile off. Every centre
        // round-trips either way, which is why this hid behind a centre-only test
        // (`crates/view/tests/camera.rs::a_click_just_inside_a_diamond_picks_that_tile`).
        (x.round() as i32, y.round() as i32)
    }

    /// **The four corners of what the camera sees, in tiles** - the parallelogram the minimap draws (the owner's "rectangle
    /// ... based on where on the map I am", 2026-11-04). Corners rather than a bounding box because the world is isometric:
    /// the screen's rectangle is a *slanted* rectangle in tile space, and an axis-aligned box would be a lie about it.
    #[must_use]
    pub fn visible_corners(&self) -> [(f32, f32); 4] {
        let (w, h) = self.viewport;
        [
            self.pick_point((0, 0)),
            self.pick_point((w as i32, 0)),
            self.pick_point((w as i32, h as i32)),
            self.pick_point((0, h as i32)),
        ]
    }

    pub fn scroll(&mut self, tiles: (f32, f32)) {
        self.origin.0 += tiles.0;
        self.origin.1 += tiles.1;
    }

    /// Pan by a **screen** direction - right, left, up and down as the player sees them.
    ///
    /// The map is drawn as diamonds, so a step in tile space moves the picture *diagonally*: the arrow keys used to pan
    /// the view "in verticals" (the owner, 2026-11-03). `project` puts a tile at `(dx - dy, dx + dy)`, so a screen step of
    /// one is `(+0.5, -0.5)` in tile space for right and `(+0.5, +0.5)` for down - exact halves, so a pan out and back
    /// lands on the same pixel.
    pub fn scroll_screen(&mut self, screen: (f32, f32)) {
        let (right, down) = screen;
        self.scroll(((right + down) / 2.0, (down - right) / 2.0));
    }

    /// The window changed size. **Only the viewport changes**: the camera's position is its own, so a resize must not
    /// re-centre it - rebuilding a `Camera` on every draw was the defect that made panning and zooming impossible while
    /// looking perfectly innocent.
    pub fn resized(&mut self, viewport: (u32, u32)) {
        self.viewport = viewport;
    }

    /// The zoom levels the game has, furthest first. A wheel notch is a notch: multiplying by a factor accumulates
    /// rounding and leaves the picture at 0.83x, which is not a zoom level anybody asked for.
    pub const ZOOM_LEVELS: [f32; 3] = [0.5, 1.0, 2.0];

    fn step_zoom(&mut self, towards: f32) {
        let current = self.zoom;
        let next = Self::ZOOM_LEVELS
            .iter()
            .copied()
            .filter(|level| {
                if towards > current {
                    *level > current + f32::EPSILON
                } else {
                    *level < current - f32::EPSILON
                }
            })
            .fold(None, |best: Option<f32>, level| {
                Some(best.map_or(level, |best| {
                    if (level - current).abs() < (best - current).abs() {
                        level
                    } else {
                        best
                    }
                }))
            });
        if let Some(next) = next {
            self.zoom = next;
        }
    }

    /// One notch closer, staying at the closest level at the end of the range.
    pub fn zoom_in(&mut self) {
        self.step_zoom(f32::INFINITY);
    }

    /// One notch further out, staying at the furthest level.
    pub fn zoom_out(&mut self) {
        self.step_zoom(f32::NEG_INFINITY);
    }

    /// A free zoom factor, for a probe or an animation. The player's control uses the levels above.
    pub fn zoom_by(&mut self, factor: f32) {
        self.zoom = (self.zoom * factor).clamp(0.25, 4.0);
    }
}

/// A rendered frame: RGBA, one row after another.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Frame {
    pub fn new(width: u32, height: u32) -> Frame {
        Frame {
            width,
            height,
            pixels: vec![0; (width as usize) * (height as usize) * 4],
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let at = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        [
            self.pixels[at],
            self.pixels[at + 1],
            self.pixels[at + 2],
            self.pixels[at + 3],
        ]
    }

    pub fn put(&mut self, x: i32, y: i32, colour: [u8; 4]) {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return;
        }
        let at = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        self.pixels[at..at + 4].copy_from_slice(&colour);
    }

    /// Draw an **upward triangle**: the soldier's silhouette (item 6). `half_w` is the base half-width and `half_h` the
    /// height above the apex, so a triangle is as tall as it is wide - the same box a square would fill, different shape.
    pub fn fill_triangle(&mut self, centre: (i32, i32), half_w: i32, half_h: i32, colour: [u8; 4]) {
        let half_w = half_w.max(1);
        let half_h = half_h.max(1);
        for row in 0..=half_h {
            // The apex is at -half_h, the base at +half_h: width grows linearly from a point to the full base.
            let width = (half_w * row * 2) / half_h;
            let y = centre.1 - half_h + row;
            self.fill_rect(centre.0 - width, y, width * 2 + 1, 1, colour);
        }
    }

    /// Fill a rectangle. **A row at a time, not a pixel at a time**: the panel is a 960x142 rectangle, which is 136,000
    /// pixel writes for a background nobody will ever look at closely, and it measured at ~130 us of a HUD that cost
    /// 151-195 us in total. The inside is written with slice copies and only the clipped edges go through `put`.
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, colour: [u8; 4]) {
        if w <= 0 || h <= 0 {
            return;
        }
        let (width, height) = (self.width as i32, self.height as i32);
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(width);
        let y1 = (y + h).min(height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let (left, right) = (x0 as usize, x1 as usize);
        for row in y0..y1 {
            let base = (row as usize) * (self.width as usize) * 4;
            let line = &mut self.pixels[base + left * 4..base + right * 4];
            for pixel in line.as_chunks_mut::<4>().0 {
                *pixel = colour;
            }
        }
    }

    /// Fill the **diamond** of the given radii about `centre`, one scanline at a time.
    ///
    /// This is the shape the game's grid is made of: at 96-pixel tiles a diamond is 96 wide and 48 tall, and
    /// neighbouring diamonds meet edge to edge, so a field of them covers the screen with no seams and no
    /// overlaps. The old renderer filled `step x step` squares at each tile's point, which under the isometric
    /// projection paints overlapping blocks - one tile drawn over the corner of four others.
    ///
    /// Every `put` clips, so a diamond that runs off the frame is cheap rather than wrong.
    pub fn fill_diamond(&mut self, centre: (i32, i32), radii: (f32, f32), colour: [u8; 4]) {
        let (rx, ry) = radii;
        if rx <= 0.0 || ry <= 0.0 || self.width == 0 || self.height == 0 {
            return;
        }
        // Clip to the frame up front, in both directions. A diamond is mostly off-screen more often than not - every
        // tile at the edge of a 960x720 view is - and a `put` per off-screen pixel cost as much as a visible one:
        // measured at 2,568 us a frame against 634 us for the square it replaced, which is where this clipping came
        // from (`crates/view/tests/frame_cost.rs`).
        let top = (centre.1 - ry.ceil() as i32).max(0);
        let bottom = (centre.1 + ry.ceil() as i32).min(self.height as i32 - 1);
        if top > bottom {
            return;
        }
        for y in top..=bottom {
            let dy = (y - centre.1) as f32;
            let across = 1.0 - (dy.abs() / ry);
            if across <= 0.0 {
                continue;
            }
            let half = (rx * across).round() as i32;
            let left = (centre.0 - half).max(0);
            let right = (centre.0 + half).min(self.width as i32 - 1);
            if left > right {
                continue;
            }
            let row = y as usize * self.width as usize;
            let from = (row + left as usize) * 4;
            let to = (row + right as usize) * 4 + 4;
            for pixel in self.pixels[from..to].as_chunks_mut::<4>().0 {
                *pixel = colour;
            }
        }
    }

    /// Fill a diamond **half-transparent**, blending `colour` over what is already there (D156).
    ///
    /// A placement ghost has to be see-through: the player is judging the ground *under* it, and an opaque preview hides the
    /// very thing it is a preview of. The blend is integer-only (`>> 8` on a 0..=255 weight) so the same picture is drawn on
    /// every machine, and it shares `fill_diamond`'s clipping - a ghost at the edge of the view costs nothing.
    pub fn blend_diamond(
        &mut self,
        centre: (i32, i32),
        radii: (f32, f32),
        colour: [u8; 4],
        weight: u8,
    ) {
        let (rx, ry) = radii;
        if rx <= 0.0 || ry <= 0.0 || self.width == 0 || self.height == 0 {
            return;
        }
        let w = u32::from(weight);
        let inv = 255 - w;
        let top = (centre.1 - ry.ceil() as i32).max(0);
        let bottom = (centre.1 + ry.ceil() as i32).min(self.height as i32 - 1);
        if top > bottom {
            return;
        }
        for y in top..=bottom {
            let dy = (y - centre.1) as f32;
            let across = 1.0 - (dy.abs() / ry);
            if across <= 0.0 {
                continue;
            }
            let half = (rx * across).round() as i32;
            let left = (centre.0 - half).max(0);
            let right = (centre.0 + half).min(self.width as i32 - 1);
            if left > right {
                continue;
            }
            let row = y as usize * self.width as usize;
            let from = (row + left as usize) * 4;
            let to = (row + right as usize) * 4 + 4;
            for pixel in self.pixels[from..to].as_chunks_mut::<4>().0 {
                for channel in 0..3 {
                    pixel[channel] = u8::try_from(
                        (u32::from(pixel[channel]) * inv + u32::from(colour[channel]) * w) >> 8,
                    )
                    .unwrap_or(u8::MAX);
                }
            }
        }
    }

    /// Draw the **outline** of a diamond: two pixels per scanline, so a marker never hides what it marks.
    ///
    /// Both axes are walked, not just the rows: a row at a time leaves the edge **dashed**, because a shallow slope moves
    /// the edge by two or three pixels between rows and the tests (and the eye) read the gaps as a broken ring.
    pub fn outline_diamond(&mut self, centre: (i32, i32), radii: (f32, f32), colour: [u8; 4]) {
        let (rx, ry) = radii;
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        for y in (centre.1 - ry.ceil() as i32)..=(centre.1 + ry.ceil() as i32) {
            let dy = (y - centre.1) as f32;
            let across = 1.0 - (dy.abs() / ry);
            if across <= 0.0 {
                continue;
            }
            let half = (rx * across).round() as i32;
            self.put(centre.0 - half, y, colour);
            self.put(centre.0 + half, y, colour);
            self.put(centre.0 - half + 1, y, colour);
            self.put(centre.0 + half - 1, y, colour);
        }
        for x in (centre.0 - rx.ceil() as i32)..=(centre.0 + rx.ceil() as i32) {
            let dx = (x - centre.0) as f32;
            let down = 1.0 - (dx.abs() / rx);
            if down <= 0.0 {
                continue;
            }
            let half = (ry * down).round() as i32;
            self.put(x, centre.1 - half, colour);
            self.put(x, centre.1 + half, colour);
            self.put(x, centre.1 - half + 1, colour);
            self.put(x, centre.1 + half - 1, colour);
        }
    }

    /// Draw the **outline of an ellipse**: a circle on the ground, seen under the isometric projection.
    ///
    /// **A diamond is not a circle.** The first version of the unit ring reused `outline_diamond` on the argument that "a
    /// circle in tile space projects to a diamond" - which is wrong: a rotated square projects to four straight edges, and the
    /// owner saw it at once ("I see a diamond, not elipse"). A circle of radius `r` centred on the ground projects to
    /// `x^2/(r*w)^2 + y^2/(r*h)^2 = 1`, so the outline's half-width at height `dy` is `rx * sqrt(1 - (dy/ry)^2)` - at half
    /// height that is **86.6%** of the full width, where a diamond has already closed to 50%.
    ///
    /// Both axes are walked, as the diamond's outline does, so a shallow slope does not leave the curve dashed.
    pub fn outline_ellipse(&mut self, centre: (i32, i32), radii: (f32, f32), colour: [u8; 4]) {
        let (rx, ry) = radii;
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        for y in (centre.1 - ry.ceil() as i32)..=(centre.1 + ry.ceil() as i32) {
            let dy = (y - centre.1) as f32;
            let across = 1.0 - (dy / ry) * (dy / ry);
            if across <= 0.0 {
                continue;
            }
            let half = (rx * across.sqrt()).round() as i32;
            self.put(centre.0 - half, y, colour);
            self.put(centre.0 + half, y, colour);
            self.put(centre.0 - half + 1, y, colour);
            self.put(centre.0 + half - 1, y, colour);
        }
        for x in (centre.0 - rx.ceil() as i32)..=(centre.0 + rx.ceil() as i32) {
            let dx = (x - centre.0) as f32;
            let down = 1.0 - (dx / rx) * (dx / rx);
            if down <= 0.0 {
                continue;
            }
            let half = (ry * down.sqrt()).round() as i32;
            self.put(x, centre.1 - half, colour);
            self.put(x, centre.1 + half, colour);
            self.put(x, centre.1 - half + 1, colour);
            self.put(x, centre.1 + half - 1, colour);
        }
    }

    /// Draw one glyph of the bitmap font: `rows` are its scanlines, `scale` multiplies each font pixel.
    ///
    /// Returns the width used, so a caller can place the next thing without keeping the font's metrics in its head.
    /// A line of text, at `scale`, with `GAP` between glyphs. Returns the width it used, which is what
    /// `font::text_width` predicts - a caller that lays out two labels side by side can trust the two to agree.
    pub fn draw_text(&mut self, x: i32, y: i32, text: &str, scale: i32, colour: [u8; 4]) -> i32 {
        let scale = scale.max(1);
        let mut at = x;
        let mut drew = false;
        for character in text.chars() {
            // **A space is room without a shape** (`font::SPACE`): the font has no blank glyph, so without this every word
            // break in the interface collapsed and `WOOD 100` was painted as `WOOD100`.
            if character == ' ' {
                // The same arithmetic `text_width` uses: a space is a `SPACE`-wide box with the usual gap after it.
                at += (font::SPACE + font::GAP) * scale;
                continue;
            }
            let Some(rows) = font::glyph(character) else {
                // **A character this font has no shape for is not drawn and takes no room.** The alternative - a box or a
                // question mark - would put a lie on the screen in place of somebody's language.
                continue;
            };
            self.draw_glyph(at, y, rows, scale, colour);
            at += (font::WIDTH + font::GAP) * scale;
            drew = true;
        }
        if drew { at - x - font::GAP * scale } else { 0 }
    }

    pub fn draw_glyph(
        &mut self,
        x: i32,
        y: i32,
        rows: &[u8; 7],
        scale: i32,
        colour: [u8; 4],
    ) -> i32 {
        let scale = scale.max(1);
        for (row, bits) in rows.iter().enumerate() {
            for column in 0..font::WIDTH {
                if bits & (1 << (font::WIDTH - 1 - column)) == 0 {
                    continue;
                }
                self.fill_rect(
                    x + column * scale,
                    y + row as i32 * scale,
                    scale,
                    scale,
                    colour,
                );
            }
        }
        font::WIDTH * scale
    }

    /// Draw a whole number, left to right. Zero prints one digit, because a blank field reads as a bug.
    pub fn draw_number(&mut self, x: i32, y: i32, value: u32, scale: i32, colour: [u8; 4]) -> i32 {
        let scale = scale.max(1);
        let mut digits = Vec::new();
        let mut rest = value;
        loop {
            digits.push(font::DIGITS[(rest % 10) as usize]);
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        let mut at = x;
        for glyph in digits.iter().rev() {
            self.draw_glyph(at, y, glyph, scale, colour);
            at += font::WIDTH * scale + font::GAP * scale;
        }
        at - x - font::GAP * scale
    }

    /// Draw "have/cap", which is how a player reads population.
    pub fn draw_ratio(
        &mut self,
        x: i32,
        y: i32,
        have: u32,
        cap: u32,
        scale: i32,
        colour: [u8; 4],
    ) -> i32 {
        let scale = scale.max(1);
        let mut at = x + self.draw_number(x, y, have, scale, colour) + font::GAP * scale;
        at += self.draw_glyph(at, y, &font::SLASH, scale, colour) + font::GAP * scale;
        at - x + self.draw_number(at, y, cap, scale, colour)
    }

    /// A binary PPM (P6): no compression, no dependency, and every image tool reads it. PNG is a
    /// conversion away and that conversion is not the renderer's business (D55).
    pub fn to_ppm(&self) -> Vec<u8> {
        let mut out = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        out.reserve((self.width as usize) * (self.height as usize) * 3);
        for pixel in self.pixels.as_chunks::<4>().0 {
            out.extend_from_slice(&pixel[..3]);
        }
        out
    }
}

/// The colours. These are the *view's* own: an asset pack replaces the sprite lookup and these become
/// its fallback, which is why they live here and not in the content pack (D55). Public because a test that
/// asks "was a building drawn?" needs the colour it is drawn in, and a palette a test cannot name is a
/// palette whose meaning nobody can assert.
pub mod palette {
    pub const GRASS: [u8; 4] = [96, 128, 64, 255];
    pub const GRASS_LIGHT: [u8; 4] = [110, 144, 72, 255];
    pub const GRASS_DARK: [u8; 4] = [84, 116, 56, 255];
    /// The tones a grass tile may take. One per tile, chosen by a hash of the tile, so the ground has texture without
    /// storing any: it is a function of position, not of state, and two renders of one snapshot stay byte-identical.
    pub const GRASS_TONES: [[u8; 4]; 3] = [GRASS, GRASS_LIGHT, GRASS_DARK];
    pub const FOREST: [u8; 4] = [32, 64, 32, 255];
    pub const UNSEEN: [u8; 4] = [8, 8, 12, 255];
    pub const EXPLORED: [u8; 4] = [64, 72, 64, 255];
    pub const PLAYER_ONE: [u8; 4] = [48, 96, 220, 255];
    pub const PLAYER_TWO: [u8; 4] = [200, 64, 48, 255];
    pub const NEUTRAL: [u8; 4] = [120, 120, 120, 255];
    /// A resource node on open ground: a pile of something the map placed.
    pub const PILE: [u8; 4] = [180, 150, 90, 255];
    /// A tree's canopy, and the darker clump that gives it some shape.
    pub const CANOPY: [u8; 4] = [56, 104, 48, 255];
    pub const CANOPY_SHADE: [u8; 4] = [40, 80, 36, 255];
    /// A tree that has been worked out: the entity stays, the canopy does not.
    pub const STUMP: [u8; 4] = [92, 72, 44, 255];
    /// **The impassable part of a building** (D162): dark, so it reads as structure rather than as a floor. It was light grey and a
    /// light grey block on light grey ground is exactly what made a yard indistinguishable from a wall.
    pub const BUILDING: [u8; 4] = [96, 100, 108, 255];
    /// **A foundation nobody has worked on** (D183 §1): the owner asked for *"light grey colour like finished farm"*, so the
    /// ghost says the ground is claimed without saying it is solid - and it stays visible, which is the half the `solids_of`
    /// rule could not give it: a site with nothing blocked in it is drawn as nothing at all.
    pub const FOUNDATION: [u8; 4] = [176, 180, 184, 255];
    /// **A building's walkable part** (D161): the town centre's yard - light, because a unit standing there must read as standing on
    /// ground, and because the gap between this and `BUILDING` *is* the virtual fence the owner asked to see.
    pub const BUILDING_YARD: [u8; 4] = [188, 196, 184, 255];
    /// **A placement ghost** (D156): the ground will take it, and the ground will not. Green and red rather than the
    /// player's own colour, because these are the two answers to one question - can this be built here - and the answer is the
    /// same whoever is asking.
    pub const PLACEMENT: [u8; 4] = [120, 220, 140, 255];
    /// **Progress**: what a building is making (D157), and the same colour the hold bar uses - a bar that is filling, not a
    /// status.
    pub const PROGRESS: [u8; 4] = [230, 180, 70, 255];
    pub const PLACEMENT_REFUSED: [u8; 4] = [230, 80, 70, 255];
    /// The HUD: a dark bar, light text, and one swatch per stockpile column in the pack's own order.
    pub const HUD_BAR: [u8; 4] = [16, 16, 20, 255];
    /// A building's **mark**: dark enough to read against the grey block, and its own colour so a test can name it.
    pub const MARK: [u8; 4] = [40, 40, 48, 255];
    pub const HUD_TEXT: [u8; 4] = [235, 235, 225, 255];
    /// The bottom panel: the same darkness as the top bar, a little more translucent so the ground still shows through.
    pub const PANEL: [u8; 4] = [18, 18, 24, 235];
    /// A health bar's empty part, so a hurt thing reads as a bar that is *short*, not as a bar that vanished.
    pub const HP_TRACK: [u8; 4] = [58, 58, 64, 255];
    /// The outcome banner: green for a won match, red for anything else. Colour is the whole vocabulary the font has
    /// (D82: digits, no words), so the banner says it this way and the tests name these two colours.
    /// A refused order's words: red enough to read as "no", light enough to read at all.
    pub const REFUSED: [u8; 4] = [230, 110, 100, 255];
    /// A widget's bevel: one lit edge along the top and left, one shadowed along the bottom and right. Placeholder or not,
    /// a flat rectangle does not read as a button - the bevel is what says "this can be pressed".
    pub const BEVEL_LIGHT: [u8; 4] = [120, 126, 148, 255];
    pub const BEVEL_DARK: [u8; 4] = [8, 8, 10, 255];
    /// The panel's zones - the command grid, the selected object, the minimap - so the bottom bar reads as three places
    /// rather than one blank slab.
    pub const ZONE: [u8; 4] = [24, 25, 31, 255];
    /// A widget's face, by state: plain, under the pointer, held down, and not available.
    pub const WIDGET: [u8; 4] = [34, 36, 44, 255];
    pub const WIDGET_HOVER: [u8; 4] = [58, 62, 78, 255];
    pub const WIDGET_PRESSED: [u8; 4] = [20, 21, 26, 255];
    pub const WIDGET_DISABLED: [u8; 4] = [26, 26, 30, 255];
    /// The menu: a wash over the world, and the row the pointer is on.
    pub const MENU_WASH: [u8; 4] = [0, 0, 0, 200];
    pub const MENU_ROW: [u8; 4] = [64, 70, 96, 255];
    pub const WON: [u8; 4] = [40, 140, 60, 255];
    pub const LOST: [u8; 4] = [150, 40, 40, 255];
    /// Selection: a white ring under what is selected, a health bar over it, and where the last order went.
    pub const SELECTION: [u8; 4] = [255, 255, 255, 255];
    pub const HP_GREEN: [u8; 4] = [80, 200, 80, 255];
    pub const HP_RED: [u8; 4] = [200, 60, 60, 255];
    pub const ORDER: [u8; 4] = [240, 220, 90, 255];
    pub const STOCK: [[u8; 4]; 4] = [
        [150, 110, 70, 255],
        [190, 70, 60, 255],
        [220, 190, 70, 255],
        [150, 150, 155, 255],
    ];
}

/// The grass tone of a tile: a hash of its coordinates, folded into the palette. No state, no RNG stream, and the same
/// answer on every machine - which is what lets a frame be compared byte for byte.
fn grass_tone(x: u16, y: u16) -> [u8; 4] {
    let mixed =
        (u32::from(x).wrapping_mul(73_856_093) ^ u32::from(y).wrapping_mul(19_349_663)) >> 7;
    palette::GRASS_TONES[(mixed % palette::GRASS_TONES.len() as u32) as usize]
}

/// Whether the tile an entity stands on is one the player has ever seen. The simulation's explored grid is the answer;
/// a view that kept its own memory of the map would be a second, silently disagreeing map.
fn explored_at(mask: &[u64], width: u16, scale: i64, position: (Fixed, Fixed)) -> bool {
    let scale = scale.max(1);
    let (x, y) = (
        position.0.raw().div_euclid(scale),
        position.1.raw().div_euclid(scale),
    );
    if x < 0 || y < 0 || x > i64::from(u16::MAX) || y > i64::from(u16::MAX) {
        return false;
    }
    let bit = y as usize * usize::from(width) + x as usize;
    mask.get(bit / 64)
        .is_some_and(|word| word & (1u64 << (bit % 64)) != 0)
}

/// A remembered thing is drawn at 60% brightness: dim enough to read as memory against the dim ground it stands on, and
/// bright enough to see what it was.
fn as_memory(colour: [u8; 4]) -> [u8; 4] {
    // Widen before multiplying: `200 * 3` overflows a `u8`, and in a release build that would wrap to a bright,
    // wrong colour rather than fail.
    let dim = |channel: u8| (u16::from(channel) * 3 / 5) as u8;
    [dim(colour[0]), dim(colour[1]), dim(colour[2]), 255]
}

/// Whether the ground under a position is forest. Used to read a resource node as a tree: a wood is where trees are,
/// and that is the map's answer rather than a table of which stockpile column is timber.
fn on_forest_ground(snapshot: &Snapshot, position: (f32, f32)) -> bool {
    let x = position.0.floor();
    let y = position.1.floor();
    if x < 0.0 || y < 0.0 {
        return false;
    }
    let (x, y) = (x as usize, y as usize);
    if x >= usize::from(snapshot.width) || y >= usize::from(snapshot.height) {
        return false;
    }
    snapshot
        .terrain
        .get(y * usize::from(snapshot.width) + x)
        .copied()
        .unwrap_or(false)
}

/// The tiles a footprint covers, given the tile an entity stands on and the pack's footprint.
///
/// The anchor is the **north corner of the diamond** and the block extends `+x/+y`: the owner's reading of the Town
/// Centre on 2026-10-31 - *"top corner is the centre, bottom corner is walkable yard, left and right corner is walkable
/// sheltered yard"* - which supersedes D83's middle anchoring. Returns inclusive `(min_x, min_y, max_x, max_y)` in tiles,
/// which is what a footprint is: a rectangle of ground, drawn as the diamond the projection implies and clicked as the
/// rectangle it is.
#[must_use]
pub fn footprint_tiles(anchor: (i32, i32), footprint: (u32, u32)) -> (i32, i32, i32, i32) {
    let across = footprint.0.max(1) as i32;
    let down = footprint.1.max(1) as i32;
    (
        anchor.0,
        anchor.1,
        anchor.0 + across - 1,
        anchor.1 + down - 1,
    )
}

/// Whether a tile is inside an entity's footprint. **One rule for one click**: `pick_at` has a `World` and the UI's
/// selection has a `Snapshot`, and when they each had their own rule a click on the body of a town centre selected
/// nothing while the window's picking knew better.
#[must_use]
pub fn footprint_covers(anchor: (i32, i32), footprint: (u32, u32), tile: (i32, i32)) -> bool {
    let (min_x, min_y, max_x, max_y) = footprint_tiles(anchor, footprint);
    tile.0 >= min_x && tile.0 <= max_x && tile.1 >= min_y && tile.1 <= max_y
}

/// **How wide a drawn body is, in pixels**: half a marker's width. The renderer's own number (D178) is the one a click has to
/// use, or the picker and the picture disagree about where a unit is - which is the defect D187 fixes.
#[must_use]
pub fn body_half(camera: &Camera) -> i32 {
    let (rx, _) = camera.radii();
    (rx * 0.20).max(2.0) as i32
}

/// **Does this pixel land on the body that is drawn for this unit?** The one definition of "where a unit is" for input: a
/// rectangle the width of the marker, standing on its point and rising two marker-heights above it - exactly the rows and columns
/// the renderer paints (`-(2 * reach)..=0` and `-reach..=reach`).
///
/// A building is not a body: it is its footprint, which `covers` answers, because a town centre is drawn four tiles wide.
#[must_use]
pub fn body_contains(entity: &EntityView, camera: &Camera, pixel: (i32, i32)) -> bool {
    if entity.kind != EntityKind::Unit {
        return false;
    }
    let reach = body_half(camera);
    let centre = camera.project(drawn_at(entity.position));
    let (dx, dy) = (pixel.0 - centre.0, pixel.1 - centre.1);
    dx.abs() <= reach && (-2 * reach..=0).contains(&dy)
}

/// The same rule, for a snapshot's own view of an entity.
#[must_use]
pub fn covers(entity: &EntityView, tile: (i32, i32)) -> bool {
    footprint_covers(
        (
            entity.position.0.floor() as i32,
            entity.position.1.floor() as i32,
        ),
        entity.footprint,
        tile,
    )
}

/// How far towards the viewer something stands. A diamond grid has a front - the bottom of the screen - so
/// `x + y` increases towards it, and a thing with a bigger `x + y` covers whatever is behind it.
///
/// A **building** uses the far corner of its footprint rather than its anchor: a 4x4 town centre covers ground up to
/// `anchor + 3`, so a unit standing at `anchor + 1` is behind the building's mass and only `anchor + 4` is in front of
/// it. Using the anchor would paint every unit standing in the building's own footprint over the building.
#[must_use]
pub fn depth_of(entity: &EntityView) -> f32 {
    match entity.kind {
        EntityKind::Building => {
            let anchor = (
                entity.position.0.floor() as i32,
                entity.position.1.floor() as i32,
            );
            let (_, _, max_x, max_y) = footprint_tiles(anchor, entity.footprint);
            (max_x + max_y) as f32
        }
        EntityKind::Resource(_) | EntityKind::Unit | EntityKind::Projectile => {
            entity.position.0 + entity.position.1
        }
    }
}

/// Everything on the ground, **back to front**: depth first, then id, so the order never depends on how the entity
/// list happened to be built. Sorting is not cosmetic on a diamond grid - without it a villager north of a house is
/// painted over the house, and the picture flickers as entities are added and removed.
#[must_use]
pub fn draw_order(snapshot: &Snapshot) -> Vec<&EntityView> {
    let mut order: Vec<&EntityView> = snapshot.entities.iter().collect();
    // Depth first, then a **layer**, then the id. The layer exists because this renderer has no sprite heights: a berry
    // bush is drawn as a short thing, but at greater depth it would paint over the villager working it - and that is
    // exactly what the owner saw in `make run` ("they disappeared as if entering a building"). So the ground cover goes
    // down first, then everything else.
    //
    // Keys are derived *inside* the comparator on purpose: precomputing them was tried and measured **slower** (10,000
    // entries: 686.8 us against 472.3 us), because the extra vector and copy cost more than a match on an enum. The
    // number is in `docs/reviews/2026-11-02-gatherer-drawing.md`.
    order.sort_by(|a, b| {
        layer_of(a)
            .cmp(&layer_of(b))
            .then_with(|| depth_of(a).total_cmp(&depth_of(b)))
            .then_with(|| a.id.cmp(&b.id))
    });
    order
}

/// Which pass an entity belongs to. Lower is painted first.
///
/// Only two passes, and the split is deliberate: **ground cover goes down first**, then everything else in depth
/// order. Buildings must still be able to cover a unit standing behind them - `a_unit_behind_a_building_is_covered_by_it`
/// says so - but a berry bush is a short thing drawn without a height, so at greater depth it used to paint over the
/// villager working it, which is the owner's "they disappeared as if entering a building".
fn layer_of(entity: &EntityView) -> u8 {
    // **Units stay above buildings**, which is the owner's own 2026-11-04 rule - *"villagers and units should be always visible over the
    // buildings/farms"* - and it was restored after D165 tried the opposite: depth-decides put a passing villager **under** the building's
    // diamond, and the owner reported exactly that (*"units are below the dark gray"*). The overlap the rule was blamed for is a **marker**
    // problem, not an ordering one: a marker is now clipped to its own tile (D166), so drawing units last cannot paint inside a wall.
    //
    // Resource nodes stay below everything: a bush is a short thing and a villager standing behind it must still be seen.
    match entity.kind {
        EntityKind::Resource(_) => 0,
        EntityKind::Building => 1,
        EntityKind::Unit | EntityKind::Projectile => 2,
    }
}

/// Draw a building's **mark**: a small dark glyph on the footprint, sized off the tile so it reads at every zoom. Each
/// mark is a distinct pattern rather than a letter, because the font has no letters worth trusting at eight pixels.
fn draw_mark(frame: &mut Frame, centre: (i32, i32), size: i32, mark: Mark, colour: [u8; 4]) {
    let size = size.max(3);
    let (h, v) = (size, size);
    match mark {
        Mark::None => {}
        // A ring: an open square outline, so what is underneath still shows.
        Mark::Ring => {
            frame.fill_rect(centre.0 - h, centre.1 - v, h * 2, 2, colour);
            frame.fill_rect(centre.0 - h, centre.1 + v - 2, h * 2, 2, colour);
            frame.fill_rect(centre.0 - h, centre.1 - v, 2, v * 2, colour);
            frame.fill_rect(centre.0 + h - 2, centre.1 - v, 2, v * 2, colour);
        }
        // A roof: two strokes meeting at the top.
        Mark::Roof => {
            for step in 0..=v {
                frame.fill_rect(centre.0 - step, centre.1 + v - step * 2, 2, 2, colour);
                frame.fill_rect(centre.0 + step, centre.1 + v - step * 2, 2, 2, colour);
            }
        }
        // A sword: a vertical blade over a crossguard.
        Mark::Sword => {
            frame.fill_rect(centre.0 - 1, centre.1 - v, 2, v * 2, colour);
            frame.fill_rect(centre.0 - h, centre.1 + v / 2, h * 2, 2, colour);
        }
        // Grain: three vertical stalks.
        Mark::Grain => {
            for offset in [-h, 0, h] {
                frame.fill_rect(centre.0 + offset - 1, centre.1 - v, 2, v * 2, colour);
            }
        }
        // A cross: two bars, the storehouse's mark.
        Mark::Cross => {
            frame.fill_rect(centre.0 - 1, centre.1 - v, 2, v * 2, colour);
            frame.fill_rect(centre.0 - h, centre.1 - 1, h * 2, 2, colour);
        }
    }
}

pub(crate) fn player_colour(player: u8) -> [u8; 4] {
    match player {
        1 => palette::PLAYER_ONE,
        2 => palette::PLAYER_TWO,
        _ => palette::NEUTRAL,
    }
}

/// Draw a snapshot. Everything on the ground is a **diamond** - the game's own 2:1 isometric grid - a building is
/// a diamond as big as its pack footprint, a unit is a dot in its player's colour, and nothing here knows what a
/// unit *is* beyond its kind, its player and the space it takes up (D55).
/// **What to call one selected thing** (D121), in one place so the window and the diagnostic picture cannot disagree.
///
/// A worker gets the **job** content names for what he is working on (`"Forager"`); otherwise the pack's **role** for the
/// unit (`"villager"`); otherwise what the row already says, which for a resource node is its column (`"wood"`).
#[must_use]
pub fn label_for(job: Option<String>, role: Option<String>, fallback: String) -> String {
    job.or(role).unwrap_or(fallback)
}

/// **Which footprint tiles a building actually blocks**, by entity id, row-major over its footprint (D161).
///
/// The renderer needs it because a building is not always solid all over: the town centre keeps a **yard** (D115), whose tiles a
/// unit may stand on. Painting the whole footprint as wall is what made a villager in the yard look like a villager inside the
/// town centre. Kept beside the `Snapshot` rather than in it so a `Snapshot` stays a picture of what is there, not a query against
/// the simulation - and so every existing caller of `Snapshot::of` is unchanged.
pub type Solids = std::collections::BTreeMap<u32, Vec<bool>>;

/// **The solid mask of every building in a snapshot.** One `tile_walkable` per footprint tile, which is the same question the
/// path search asks, so the picture cannot disagree with the collision (D159's rule, applied to the inside of a footprint).
#[must_use]
pub fn solids_of(world: &ruage_sim::World, snapshot: &Snapshot) -> Solids {
    let mut solids = Solids::new();
    for entity in &snapshot.entities {
        if entity.kind != EntityKind::Building {
            continue;
        }
        let (across, down) = entity.footprint;
        let anchor = (
            entity.position.0.floor() as i32,
            entity.position.1.floor() as i32,
        );
        let (min_x, min_y, _, _) = footprint_tiles(anchor, (across, down));
        let mut mask = Vec::with_capacity((across * down) as usize);
        for dy in 0..down as i32 {
            for dx in 0..across as i32 {
                let (x, y) = (min_x + dx, min_y + dy);
                mask.push(x < 0 || y < 0 || !world.tile_walkable(x as u16, y as u16));
            }
        }
        solids.insert(entity.id, mask);
    }
    solids
}

pub fn render(snapshot: &Snapshot, camera: &Camera) -> Frame {
    render_with_solids(snapshot, camera, &Solids::new())
}

/// The renderer proper: `solids` names the footprint tiles a building blocks, so the walkable part of a footprint (the town
/// centre's yard) is painted as the ground it is.
pub fn render_with_solids(snapshot: &Snapshot, camera: &Camera, solids: &Solids) -> Frame {
    let mut frame = Frame::new(camera.viewport.0, camera.viewport.1);
    let (rx, ry) = camera.radii();
    let (w, h) = (frame.width as i32, frame.height as i32);

    // The tiles the camera can see. The visible region of a diamond grid is itself a diamond, so the range comes
    // from all four corners of the frame (a two-corner box clips the top and bottom of the picture), plus a tile
    // of margin because a tile's diamond sticks out half a tile past its centre.
    let corners = [
        camera.pick((0, 0)),
        camera.pick((w - 1, 0)),
        camera.pick((0, h - 1)),
        camera.pick((w - 1, h - 1)),
    ];
    let min_x = corners.iter().map(|c| c.0).min().unwrap_or(0) - 1;
    let max_x = corners.iter().map(|c| c.0).max().unwrap_or(-1) + 1;
    let min_y = corners.iter().map(|c| c.1).min().unwrap_or(0) - 1;
    let max_y = corners.iter().map(|c| c.1).max().unwrap_or(-1) + 1;

    for y in min_y.max(0)..=max_y.min(i32::from(snapshot.height) - 1) {
        for x in min_x.max(0)..=max_x.min(i32::from(snapshot.width) - 1) {
            let (x, y) = (x as u16, y as u16);
            let forest = snapshot
                .terrain
                .get(usize::from(y) * usize::from(snapshot.width) + usize::from(x))
                .copied()
                .unwrap_or(false);
            let colour = match snapshot.tile_vision(x, y) {
                TileVision::Unseen => palette::UNSEEN,
                TileVision::Explored => palette::EXPLORED,
                TileVision::Visible if forest => palette::FOREST,
                TileVision::Visible => grass_tone(x, y),
            };
            let centre = camera.project((x as f32, y as f32));
            frame.fill_diamond(centre, (rx, ry), colour);
        }
    }

    // **A building's yard is ground** (D163): the walkable part of a footprint is painted here, with the terrain and before every
    // entity, so a unit standing in it is drawn *on* it. Painting the yard in the entity pass meant the building was painted after
    // any unit with a smaller depth - which is every unit north of it - and a villager in the yard ended up either hidden or, worse,
    // half-covered in a way that reads as "standing on the structure".
    for entity in draw_order(snapshot) {
        if entity.kind != EntityKind::Building {
            continue;
        }
        let (across, down) = entity.footprint;
        let anchor = (
            entity.position.0.floor() as i32,
            entity.position.1.floor() as i32,
        );
        let (min_x, min_y, _, _) = footprint_tiles(anchor, (across, down));
        let Some(mask) = solids.get(&entity.id) else {
            continue;
        };
        for ty in min_y..=(min_y + down as i32 - 1) {
            for tx in min_x..=(min_x + across as i32 - 1) {
                let index = ((ty - min_y) * across as i32 + (tx - min_x)) as usize;
                if mask.get(index).copied().unwrap_or(true) {
                    continue;
                }
                let tone = if entity.remembered {
                    as_memory(palette::BUILDING_YARD)
                } else {
                    palette::BUILDING_YARD
                };
                frame.fill_diamond(camera.project((tx as f32, ty as f32)), (rx, ry), tone);
            }
        }
    }

    // One pass, back to front: a diamond grid has an unambiguous front, and sorting by depth is what makes a unit
    // standing in front of a building cover it while one standing behind is covered (`draw_order`).
    for entity in draw_order(snapshot) {
        match entity.kind {
            EntityKind::Projectile => {}
            EntityKind::Resource(_) => {
                // A node is a **body**, so it is drawn with the body conversion (D168/D172): a map node stands at the centre of its
                // tile, and the tile's diamond is centred on the tile's point, so the raw position would paint it a quarter of a tile out.
                let tint = |colour: [u8; 4]| {
                    if entity.remembered {
                        as_memory(colour)
                    } else {
                        colour
                    }
                };
                let centre = camera.project(drawn_at(entity.position));
                if on_forest_ground(snapshot, entity.position) {
                    // A tree: a canopy, with a darker clump for shape, or a stump where the wood is gone. The canopy
                    // is smaller than a tile, so a wood shows the forest floor between its trunks.
                    if entity.amount == 0 {
                        frame.fill_diamond(centre, (rx * 0.22, ry * 0.22), tint(palette::STUMP));
                    } else {
                        frame.fill_diamond(centre, (rx * 0.55, ry * 0.55), palette::CANOPY);
                        frame.fill_diamond(
                            (centre.0 - (rx * 0.3) as i32, centre.1 + (ry * 0.2) as i32),
                            (rx * 0.35, ry * 0.35),
                            palette::CANOPY_SHADE,
                        );
                    }
                } else {
                    frame.fill_diamond(centre, (rx * 0.6, ry * 0.6), tint(palette::PILE));
                }
            }
            EntityKind::Building => {
                // **One diamond per tile of the footprint** (D159). It used to be a single diamond `across * rx` wide,
                // centred on the block - and that is a *different shape* from the block: the union of four tile diamonds has
                // four corners that a single diamond does not reach, so a 2x2 house painted its middle and left its own four
                // corners as grass. The engine blocks those corners (the walk grid takes every tile of the footprint), so the
                // picture offered ground that the collision refused: a villager walking past a corner it could **not** stand on
                // looked like a villager walking over the house's tiles. Drawing tile by tile makes the silhouette exactly the
                // tiles the engine blocks, which is the only thing a tile renderer can promise.
                let (across, down) = entity.footprint;
                let anchor = (
                    entity.position.0.floor() as i32,
                    entity.position.1.floor() as i32,
                );
                let (min_x, min_y, max_x, max_y) = footprint_tiles(anchor, entity.footprint);
                let centre =
                    camera.project(((min_x + max_x) as f32 / 2.0, (min_y + max_y) as f32 / 2.0));
                // **An untouched foundation is a ghost, not a wall** (D183 §1): light grey, every tile of the footprint, so
                // the owner and their allies see what they have claimed. Its tiles are walkable, so `solids_of` marks them all
                // as not-solid and the loop below would paint none of them - the ghost would be invisible to its own owner.
                let ghost = entity.construction.is_some_and(|progress| progress == 0.0);
                let colour = if ghost {
                    palette::FOUNDATION
                } else if entity.remembered {
                    as_memory(palette::BUILDING)
                } else {
                    palette::BUILDING
                };
                if ghost {
                    // **The same point the ground puts the tile on** (D160): a tile's diamond is centred at its integer
                    // point, so a footprint drawn half a tile off sits around the ground it does not own.
                    for ty in min_y..=max_y {
                        for tx in min_x..=max_x {
                            let at = camera.project((tx as f32, ty as f32));
                            frame.fill_diamond(at, (rx, ry), colour);
                        }
                    }
                    continue;
                }
                for ty in min_y..=max_y {
                    for tx in min_x..=max_x {
                        // **Solid part or yard** (D161): the block is painted with the colour of the tiles the engine blocks, and a
                        // walkable tile of the footprint (the town centre's yard) gets the lighter tone - so a unit standing there
                        // is standing on ground the picture admits exists.
                        let index = ((ty - min_y) * across as i32 + (tx - min_x)) as usize;
                        let solid = solids
                            .get(&entity.id)
                            .and_then(|mask| mask.get(index))
                            .copied()
                            .unwrap_or(true);
                        // The **yard is ground and was painted with it** (D163); only the structure belongs in this pass, so a
                        // unit in the yard is never covered by the building it stands in.
                        if !solid {
                            continue;
                        }
                        let tone = colour;
                        // **The same pixel the ground puts that tile on**: a tile's diamond is centred at the integer point
                        // `(x, y)` (see the terrain pass above), so a building drawn at `(x + 0.5, y + 0.5)` sat half a tile
                        // down-and-right of the ground it owns (D160).
                        let at = camera.project((tx as f32, ty as f32));
                        frame.fill_diamond(at, (rx, ry), tone);
                    }
                }
                let _ = (across, down);
                // **A mark per role** (item 6): a glyph in the building's own outline colour, on the footprint, so a
                // glance says which building is which. Content names the mark; this crate only knows the shapes.
                draw_mark(
                    &mut frame,
                    centre,
                    (rx * 0.5).max(4.0) as i32,
                    entity.mark,
                    palette::MARK,
                );
            }
            EntityKind::Unit => {
                // **Two frames, one conversion** (D168). A tile's diamond is centred on the tile's **point** (`project((x, y))`),
                // so the tile named `(x, y)` covers `x - 0.5 .. x + 0.5` on screen. The simulation's tile `(x, y)` covers
                // `x .. x + 1` and a settled unit stands at its **centre**, `x + 0.5`. Drawn raw, that landed on a corner of four
                // diamonds - half a tile below and right of the tile it was standing in, which is the owner's screenshot: a blue
                // square whose centre sat well inside a building's dark grey. `- 0.5` is the whole conversion.
                let centre = camera.project(drawn_at(entity.position));
                let colour = player_colour(entity.player);
                // **A quarter of a tile, and the body stands on its point** (D178). The owner, with a screenshot: *"the circle moves a bit elsewhere
                // than it should... the unit above it stops a bit further"* - the simulation had it right (a move lands on the tile it named), but the
                // silhouette was drawn **centred** on the point, so its visible mass hung half a shape below the place it stood and the selection
                // ellipse, which is centred on the point, looked high. A body is drawn with its **base on the point**, the way a sprite's feet are.
                // A fifth rather than the old 0.30 because the body now rises a full `2 * half` above the point, and the tile's diamond narrows as it
                // rises: at height `2 * half` it is only `rx * (1 - 2 * half / ry) = rx - 4 * half` wide, so a body of half-width `half` fits whole
                // exactly when `5 * half <= rx`. A fifth is that, and the head is no longer cut off by the tile's own corner.
                let half = body_half(camera);
                // **A unit's marker is clipped to the tile it stands on** (D166). Tiles share edges, so a marker wider than its own
                // diamond paints into the *next* tile - and when that neighbour is a building, the unit appears to stand inside it,
                // whatever the depth order says. Shrinking the marker only moves the threshold; clipping ends the class: no unit pixel
                // can land on a tile the unit is not standing on.
                // The clip is a diamond centred on the **marker's own centre**. For a settled unit that centre *is* its tile's diamond
                // centre (that is what D168 fixed), so the clip is the tile and the marker cannot reach a neighbour. For a unit in
                // motion it follows the body, which is what makes the clip invisible instead of making the marker slide.
                let clip = |px: i32, py: i32| -> bool {
                    let dx = (px - centre.0) as f32;
                    let dy = (py - centre.1) as f32;
                    dx.abs() / rx + dy.abs() / ry <= 1.0
                };
                // **A worker is a square, a soldier a triangle** (item 6): one glance tells the two apart, and the shapes come from
                // content's roles, never from this crate's guess. Both are painted pixel by pixel so the tile clip applies to every
                // shape alike - a `fill_rect` cannot be clipped to a diamond.
                let reach = half.max(1);
                // Rows run from `-2 * reach` (the top) to `0` (the **base**, on the point): the body stands on the ground it stands on.
                for py in -(2 * reach)..=0 {
                    for px in -reach..=reach {
                        let inside_shape = match entity.shape {
                            Silhouette::Square => true,
                            Silhouette::Dot => {
                                let dy = py + reach;
                                px * px + dy * dy <= reach * reach
                            }
                            Silhouette::Triangle => {
                                // Apex up, base down: half-width grows linearly from the tip to the base.
                                let across = (-py) as f32 / (2.0 * reach as f32);
                                (px as f32).abs() <= across * reach as f32
                            }
                        };
                        if !inside_shape {
                            continue;
                        }
                        let (at, y) = (centre.0 + px, centre.1 + py);
                        if !clip(at, y) {
                            continue;
                        }
                        frame.put(at, y, colour);
                    }
                }
            }
        }
    }
    frame
}

/// What the player has picked, and where they last sent it. The renderer's second input: `render` draws the world,
/// `render_with` draws the world and what the player is doing with it.
///
/// It carries **ids, not entities**, because the selection outlives a frame - a unit can die between the click and the
/// next draw, and a highlight that kept a copy of the entity would paint a ghost.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Highlights<'a> {
    pub selected: &'a [u32],
    pub order: Option<(f32, f32)>,
    /// **Permanent inspect aid**: when true, each visible unit's raw id is drawn above its body, so a report
    /// like "villager 21 behaves this way" can be checked against the picture. Registered as a permanent
    /// inspect aid in `docs/next-step.md` ("permanent inspect aids + session save"); default off must stay
    /// pixel-identical to no highlights.
    pub show_ids: bool,
}

/// Draw a snapshot and the player's marks over it: a ring around every selected thing (its footprint for a building),
/// its health bar, and where the last order went.
pub fn render_with(snapshot: &Snapshot, camera: &Camera, highlights: &Highlights) -> Frame {
    render_with_solids_and(snapshot, camera, highlights, &Solids::new())
}

/// **Everything the window draws**: the ground, the buildings with their solid and walkable parts, then the highlights.
pub fn render_with_solids_and(
    snapshot: &Snapshot,
    camera: &Camera,
    highlights: &Highlights,
    solids: &Solids,
) -> Frame {
    let mut frame = render_with_solids(snapshot, camera, solids);
    draw_highlights(&mut frame, snapshot, camera, highlights);
    frame
}

/// **Where a unit's ground point and its health-bar row are**: one definition, so the bar and the
/// id label above it cannot drift apart - the label must name the same head the bar sits on.
fn unit_anchor(camera: &Camera, position: (f32, f32)) -> ((i32, i32), i32) {
    let centre = camera.project(drawn_at(position));
    (centre, centre.1 - 2 * body_half(camera) - 9)
}

/// The marks themselves, drawn over an existing frame. Rings are **outlines** so they never hide what they mark, and a
/// health bar sits above the silhouette, clear of the ring.
pub fn draw_highlights(
    frame: &mut Frame,
    snapshot: &Snapshot,
    camera: &Camera,
    highlights: &Highlights,
) {
    let (rx, ry) = camera.radii();
    for entity in &snapshot.entities {
        if !highlights.selected.contains(&entity.id) {
            continue;
        }
        // **A unit's ring is its own body's**, not its footprint's (owner, 2026-11-05: *"Units have around legs a circle.
        // Smaller units have smaller circle ... bigger units have bigger circle"*). The pack's radius is the number the
        // simulation uses for standoff, so the ring the player sees is the ring that decides spacing - times content's
        // `ring_scale`, because a ring drawn exactly on the collision circle cuts through the sprite's feet.
        //
        // A **building** keeps the footprint ring it had: its body *is* its footprint, and a farm's 1.5 radius would draw a
        // ring inside its own walls.
        let (centre, half, curved, bar_y) = if entity.kind == EntityKind::Unit {
            // The same tile-centre conversion as the marker (D168), or the white ellipse is half a tile below the body it rings.
            let (centre, bar_y) = unit_anchor(camera, entity.position);
            let scale = entity.radius.max(0.0) * snapshot.ring_scale;
            let half = (rx * scale, ry * scale);
            // **The ring sits round the feet** (D179). The owner, twice: *"align the center of the ellipse with the bottom side of the
            // square/triangle"*, then *"the circle is supposed to be at the bottom, not waist. The unit is above the circle."* With the body
            // anchored by its base (D178) and the ring centred on the same point, half the ellipse lay on the **grass below** the body - a circle
            // the unit stood behind. Raised by its own half-height, the ellipse's lowest row is the base and the ring embraces the ankles.
            // **The circle's centre is the ground point** (D274, the owner: *"I want the center of the circle be the place where
            // unit stands on and where the center of the unit base goes to"*). D179 raised the ellipse by its own half-height so
            // its lowest row touched the feet - he had asked for that with *"align the center of the ellipse with the bottom side of
            // the square/triangle"*, and the latest word supersedes it: the centre of the circle is where the unit stands, and the
            // sprite's base rises from that same point.
            // **A body is a circle**, so its ring is an ellipse: the owner saw the diamond and said so.
            (centre, half, true, bar_y)
        } else {
            let (across, down) = entity.footprint;
            let anchor = (
                entity.position.0.floor() as i32,
                entity.position.1.floor() as i32,
            );
            let (min_x, min_y, max_x, max_y) = footprint_tiles(anchor, entity.footprint);
            let centre =
                camera.project(((min_x + max_x) as f32 / 2.0, (min_y + max_y) as f32 / 2.0));
            // A **building** is its footprint, and a footprint is a tile: a diamond is the honest outline there - drawn **just
            // outside** it (D161). At 0.9 it sat inside the grey block, which the owner read as "the white diamond is too small"
            // and, worse, left the block's outer edge looking like ground a unit could stand on.
            let bar_y = centre.1 - (ry * down as f32 + 2.0) as i32 - 9;
            (
                centre,
                (rx * across as f32 + 2.0, ry * down as f32 + 2.0),
                false,
                bar_y,
            )
        };
        if curved {
            frame.outline_ellipse(centre, half, palette::SELECTION);
        } else {
            frame.outline_diamond(centre, half, palette::SELECTION);
        }
        // A health bar above the top vertex, green for what is left and red for what is gone.
        let bar_width = (rx * 0.6).max(8.0) as i32;
        let bar_x = centre.0 - bar_width / 2;
        // **Above the head, not above the feet** (D178): a unit's body now rises its full height from the point it stands on, so the
        // bar clears the body's own top row rather than the ring's radius. `bar_y` arrived with the tuple above:
        // for a unit from `unit_anchor`, for a building from its footprint's top vertex.
        // A dark border first: a three-pixel bar in green over grass is invisible, which the rendered picture showed and
        // no pixel-count test could.
        frame.fill_rect(bar_x - 1, bar_y - 1, bar_width + 2, 5, palette::HUD_BAR);
        let filled = (bar_width as f32 * entity.hp_fraction.clamp(0.0, 1.0)).round() as i32;
        frame.fill_rect(bar_x, bar_y, bar_width, 3, palette::HP_RED);
        if filled > 0 {
            frame.fill_rect(bar_x, bar_y, filled, 3, palette::HP_GREEN);
        }
    }
    // **Permanent inspect aid** (register in `docs/next-step.md`): the raw id above each visible unit, so a
    // report naming a villager can be found in the picture. Off by default and pixel-identical then.
    if highlights.show_ids {
        for entity in &snapshot.entities {
            if entity.kind != EntityKind::Unit {
                continue;
            }
            // The same anchor the health bar uses (`unit_anchor`), or the label would name a different head than the bar does.
            let (centre, bar_y) = unit_anchor(camera, entity.position);
            let label = entity.id.to_string();
            let label_width = font::text_width(&label, 1);
            let label_x = centre.0 - label_width / 2;
            let label_y = bar_y - font::HEIGHT - 2;
            // A dark backing like the health bar's border, or light text on light grass is unreadable.
            // `fill_rect`/`draw_text` clip off-screen, so a unit at the view's edge needs no special case.
            frame.fill_rect(
                label_x - 1,
                label_y - 1,
                label_width + 2,
                font::HEIGHT + 2,
                palette::HUD_BAR,
            );
            frame.draw_text(label_x, label_y, &label, 1, palette::HUD_TEXT);
        }
    }
    if let Some(at) = highlights.order {
        // **The cross is drawn where a body at that point is drawn** (D274). The order carries a **world** point (D273), and
        // `project` speaks the projection's tile space, so projecting it raw put the cross **half a tile down and to the right** of
        // the pixel the player clicked - the owner, with the fix before this one in: *"Wherever I click, the yellow cross appears
        // lower then were I click."* One conversion for every consumer: a body, its ring, its bar and the mark all go through
        // `drawn_at`.
        let centre = camera.project(drawn_at(at));
        for offset in -4i32..=4 {
            frame.put(centre.0 + offset, centre.1, palette::ORDER);
            frame.put(centre.0, centre.1 + offset, palette::ORDER);
        }
    }
}

/// The window's speed multiplier (the owner's speed-selector item). **Pacing, not state:** the simulation is fixed-rate
/// (D16), so a speed change is the window running more or fewer ticks per interval and nothing in the match knows it.
/// A change mid-match is allowed - it is how fast a person is watching - and it is not recorded in the simulation,
/// because a replay is a tick stream and a viewer's pace is not part of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speed {
    One,
    OneAndAHalf,
    Two,
    Three,
    Five,
}

impl Speed {
    pub const ALL: [Speed; 5] = [
        Speed::One,
        Speed::OneAndAHalf,
        Speed::Two,
        Speed::Three,
        Speed::Five,
    ];

    /// Ticks per interval in **thousandths**: 1.5x is exact and never drifts, where a float would round every frame.
    #[must_use]
    pub fn milli(self) -> u32 {
        match self {
            Speed::One => 1000,
            Speed::OneAndAHalf => 1500,
            Speed::Two => 2000,
            Speed::Three => 3000,
            Speed::Five => 5000,
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Speed::One => "1x",
            Speed::OneAndAHalf => "1.5x",
            Speed::Two => "2x",
            Speed::Three => "3x",
            Speed::Five => "5x",
        }
    }
}

/// Turns a speed into **whole ticks per interval** without losing the fraction: the remainder is carried, so 1.5x over
/// two intervals runs three ticks and never one-and-a-half rounded down to one for ever.
#[derive(Debug, Clone)]
pub struct Pace {
    speed: Speed,
    carry_milli: u32,
}

impl Pace {
    #[must_use]
    pub fn new(speed: Speed) -> Pace {
        Pace {
            speed,
            carry_milli: 0,
        }
    }

    #[must_use]
    pub fn speed(&self) -> Speed {
        self.speed
    }

    /// Change the speed **mid-match**: the carry is kept, so a change never gives or takes a partial tick.
    pub fn set(&mut self, speed: Speed) {
        self.speed = speed;
    }

    /// How many ticks this interval runs.
    pub fn ticks(&mut self) -> u32 {
        self.carry_milli += self.speed.milli();
        let whole = self.carry_milli / 1000;
        self.carry_milli %= 1000;
        whole
    }
}

/// The clock that keeps a 20 Hz simulation and a free-running render apart (D56).
///
/// A frame asks how many ticks to run; the remainder is kept, so sixty frames a second at twenty ticks a
/// second is exactly three frames per tick and never drifts. Catch-up is capped, because a machine that
/// stalls for a second should not then run a thousand ticks inside one frame.
#[derive(Debug, Clone)]
pub struct Clock {
    tick_ms: f64,
    accumulator_ms: f64,
    max_catch_up: u32,
}

impl Clock {
    pub fn new(tick_rate_hz: u32) -> Clock {
        Clock {
            tick_ms: 1000.0 / f64::from(tick_rate_hz.max(1)),
            accumulator_ms: 0.0,
            max_catch_up: 5,
        }
    }

    /// How many simulation ticks this frame should run.
    pub fn ticks_for(&mut self, frame_ms: f64) -> u32 {
        self.accumulator_ms += frame_ms.max(0.0);
        let mut ticks = 0;
        while self.accumulator_ms >= self.tick_ms && ticks < self.max_catch_up {
            self.accumulator_ms -= self.tick_ms;
            ticks += 1;
        }
        // A frame that took longer than the cap can catch up is a frame the match skipped ahead on: the
        // accumulated time is dropped rather than repaid, or every later frame would try to catch up.
        if self.accumulator_ms > self.tick_ms * f64::from(self.max_catch_up) {
            self.accumulator_ms = 0.0;
        }
        ticks
    }

    /// How far between the last tick and the next, 0..1, for a renderer that interpolates.
    pub fn alpha(&self) -> f32 {
        (self.accumulator_ms / self.tick_ms).clamp(0.0, 1.0) as f32
    }
}

/// What stands under a tile: the **unit** if one is there, otherwise a building or resource. Own units win a tie, because
/// clicking a villager standing on a farm should select the villager.
///
/// Here rather than in the window binary for one reason: input is the part of a game that is easiest to get subtly wrong
/// (off-by-one tiles, wrong tie-breaking) and the hardest to test through a screen. This is a pure function of a world and
/// a tile, so it can be tested without one.
#[must_use]
pub fn pick_at(world: &ruage_sim::World, tile: (i32, i32)) -> Option<ruage_sim::EntityId> {
    let scale = world.scale();
    let mut best: Option<(u8, u32, ruage_sim::EntityId)> = None;
    for entity in world.entities() {
        // Anywhere on the footprint, not only on the anchor tile: a 4x4 town centre is drawn four tiles wide, so a
        // player who clicks the body of the building they can see must select it. The space is the pack's and so is
        // the size - nothing here knows what a town centre is.
        let anchor = (
            (entity.position.0.raw() / scale) as i32,
            (entity.position.1.raw() / scale) as i32,
        );
        let footprint = entity
            .unit
            .and_then(|unit| world.footprint_of(unit))
            .unwrap_or((1, 1));
        if !footprint_covers(anchor, footprint, tile) {
            continue;
        }
        let rank = if entity.kind == ruage_sim::EntityKind::Unit {
            0
        } else {
            1
        };
        // Same rank: the lower id, so the answer does not depend on iteration order.
        let key = (rank, entity.id.0);
        if best.is_none_or(|(best_rank, best_id, _)| key < (best_rank, best_id)) {
            best = Some((rank, entity.id.0, entity.id));
        }
    }
    best.map(|(_, _, id)| id)
}
