//! A window onto the simulation - blocks and all, for now.
//!
//! ```text
//! cargo run -p ruage-view --bin window -- config/ [--ticks-per-frame N]
//! ```
//!
//! The loop is the point, not the picture: the simulation runs at its own fixed rate (`sim.toml`'s `tick_rate_hz`) and the
//! window draws whatever tick the world has reached, so the two are decoupled and the sim never learns that a screen
//! exists (D55). The rasteriser produces a plain pixel buffer, and `softbuffer` puts it on the surface - no GPU, no
//! shaders, nothing that can disagree with the headless build about what a tick is.
//!
//! What it does not have yet: input (no selection, no orders), a HUD, sprites, terrain art. Those are the next steps in
//! `docs/next-step.md`, and each of them is additive: the loop stays, the blit stays.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use ruage_data::{Economy, Map, Units};
use ruage_script::{Runner, SAVED_SESSION_VERSION, SavedSession, load_scenario_file};
use ruage_sim::World;
use ruage_view::placement::Placement;
use ruage_view::ui;
use ruage_view::{
    Camera, Highlights, Pace, Snapshot, Speed, draw_placement, render_with_solids_and,
};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

struct Config {
    settings: ruage_data::Sim,
    map: Map,
    economy: Economy,
    units: Units,
    combat: ruage_data::Combat,
    resources: ruage_data::Resources,
    /// **What a working villager is called** (D121), from `jobs.toml`: content's words, not the engine's.
    jobs: ruage_data::Jobs,
    // A window that plays the pack but installs no behaviour shows villagers standing on a berry bush: the content
    // policy only *reallocates* villagers, and without the rules nothing trains or builds. So the view loads what the
    // headless runner loads - research, civs and the scenario - rather than a subset that looks alive.
    techs: ruage_data::Techs,
    effects: ruage_data::Effects,
    civs: ruage_data::Civs,
    scenario: ruage_script::Scenario,
}

fn load(config: &Path) -> Result<Config, String> {
    let resources = ruage_data::load_resources_file(&config.join("resources.toml"))
        .map_err(|err| format!("resources.toml: {err}"))?;
    Ok(Config {
        settings: ruage_data::load_sim_file(&config.join("sim.toml"))
            .map_err(|err| format!("sim.toml: {err}"))?,
        map: ruage_data::load_map_file(&config.join("map.toml"), &resources)
            .map_err(|err| format!("map.toml: {err}"))?,
        economy: ruage_data::load_economy_file(&config.join("economy.toml"))
            .map_err(|err| format!("economy.toml: {err}"))?,
        units: ruage_data::load_units_file(&config.join("gamedata/units.toml"))
            .map_err(|err| format!("units.toml: {err}"))?,
        combat: ruage_data::load_combat_file(&config.join("combat.toml"))
            .map_err(|err| format!("combat.toml: {err}"))?,
        techs: ruage_data::load_techs_file(&config.join("gamedata/techs.toml"))
            .map_err(|err| format!("techs.toml: {err}"))?,
        effects: ruage_data::load_effects_file(&config.join("gamedata/effects.toml"))
            .map_err(|err| format!("effects.toml: {err}"))?,
        civs: ruage_data::load_civs_file(&config.join("gamedata/civs.toml"))
            .map_err(|err| format!("civs.toml: {err}"))?,
        // The same match the headless runner plays, so what the window shows is what the tests assert.
        scenario: load_scenario_file(&config.join("acceptance.toml"))
            .map_err(|err| format!("acceptance.toml: {err}"))?,
        resources,
        // An absent file is a pack without job names: every worker keeps his unit's role, which is what the panel said
        // before this table existed.
        jobs: ruage_data::load_jobs_file(&config.join("jobs.toml")).unwrap_or_default(),
    })
}

/// The one save slot (register in `docs/next-step.md`): a match session in a
/// `saves/` directory beside where the window was launched from, beside the
/// other player saves `.gitignore` keeps local.
fn save_file() -> PathBuf {
    PathBuf::from("saves").join("save.state")
}

/// Where a save is written before it renames over its slot: the slot is
/// replaced atomically, so a crash mid-write leaves the previous save, never
/// a torn one.
fn save_tmp_for(slot: &Path) -> PathBuf {
    // Appended to the slot's own full name (`save.state` -> `save.state.tmp`), so any
    // slot keeps its own beside-it tmp: `with_extension` would replace rather than
    // append, collapsing slots that differ only in extension onto one tmp name.
    let mut tmp = slot.as_os_str().to_os_string();
    tmp.push(".tmp");
    PathBuf::from(tmp)
}

/// The content pack as it stood at launch, for the save slot's drift check
/// (`ruage_view::session_pack_refusal`): loaded once, in `main`, and here in
/// the tests, so the two cannot disagree about what "at launch" means. A
/// failure is captured, not fatal: the window still opens on the tables
/// `load` read, and only save/load refuse, naming the error.
fn launch_pack(config_dir: &Path) -> (Option<ruage_data::ContentPack>, Option<String>) {
    match ruage_data::ContentPack::load(config_dir) {
        Ok(pack) => (Some(pack), None),
        Err(err) => (None, Some(err.to_string())),
    }
}

/// The whole application: one world, one window, one accumulator.
struct App {
    config: Config,
    /// The config directory the window was launched with, kept so a save or a
    /// load can load the content pack (`ContentPack::load`) that a saved
    /// session's world bytes name by identity. Loaded per save/load, never
    /// cached: editing the pack between launch and save must refuse, not be
    /// silently written under the launch-time identity.
    config_dir: PathBuf,
    /// The content pack as it stood at launch (see `launch_pack`): the
    /// identity this match was seeded under, against which every save/load's
    /// fresh pack is checked for drift (`session_pack_refusal`).
    launch_pack: Option<ruage_data::ContentPack>,
    /// Why the launch pack could not be loaded, when it could not: save and
    /// load refuse naming it rather than guess at the launch identity.
    launch_pack_error: Option<String>,
    /// The save slot's path: `save_file()` in production. A field so the bin
    /// test can redirect it to a temp directory instead of sweeping (and
    /// potentially deleting) a developer's real slot in `crates/view/saves/`.
    save_path: PathBuf,
    world: Option<World>,
    /// The scenario's steps and the personality's rules. `None` until the world is seeded.
    runner: Option<Runner>,
    window: Option<std::rc::Rc<Window>>,
    surface: Option<softbuffer::Surface<std::rc::Rc<Window>, std::rc::Rc<Window>>>,
    context: Option<softbuffer::Context<std::rc::Rc<Window>>>,
    camera: Camera,
    /// Where the last order went, so the picture can show it. A tile, not an entity: the order is a place.
    order: Option<(f32, f32)>,
    /// How long one simulation tick takes in wall-clock terms: the accumulator's unit.
    tick: Duration,
    /// Time not yet spent on a tick.
    accumulated: Duration,
    last_frame: Instant,
    /// Ticks run so far, shown in the title so a screenshot proves the loop is alive.
    ticks: u64,
    /// Set when a tick failed: the loop keeps drawing the last good state and stops stepping. A sim error is not something
    /// to retry twenty times a second - it would neither fix itself nor leave the state coherent.
    failed: bool,
    /// The seed, so a window session can be reproduced headless.
    seed: u64,
    /// What the player has selected. Orders go to these and nothing else, exactly as a test would name them. It is the
    /// view's own `Selection` - the type that knows how a click, a box and a double-click pick - rather than a second,
    /// hand-rolled copy of the rules.
    selection: ui::Selection,
    /// Where the left button went down: a press and a release in the same place is a click, further apart is a box.
    press_at: Option<(i32, i32)>,
    /// **A press that began on the minimap is holding the view**: the camera follows the pointer until release, which is what
    /// makes the minimap's box grabbable by its inside as well as its edge (the owner's note, 2026-11-04).
    minimap_drag: bool,
    /// When and where the last left click landed, so a second one in the same place in time is a double-click.
    last_click: Option<(Instant, (i32, i32))>,
    /// The last refusal and the tick it happened on: shown in the HUD for a few seconds, because an order that was not
    /// accepted has to look different from one that was.
    notice: Option<(String, u64)>,
    /// Escape opens this: a modal that stops the clock (`step` returns early) and offers resume, save, load, the
    /// unit-id toggle, restart and quit.
    menu_open: bool,
    menu_hover: Option<usize>,
    /// **The command card**: what the selected building offers, each button with the command it would send. Rebuilt when
    /// the selection changes or an order lands, never per frame - it is a query over every tech the building knows.
    card: Vec<(ui::CardButton, ruage_sim::CardTarget)>,
    card_hover: Option<usize>,
    /// Which of the bar's five buttons the pointer is on.
    bar_hover: Option<usize>,
    /// Paused freezes the accumulator rather than the loop: the window keeps drawing, the match stops.
    paused: bool,
    /// **Permanent inspect aid** (register in `docs/next-step.md`): whether each unit's raw id is drawn
    /// above its body. Toggled by `I` and by menu row 3; passed through to `Highlights` and `draw_menu`.
    show_ids: bool,
    /// The window's pace (1x, 1.5x, 2x, 3x, 5x). **Presentation only**: the simulation is fixed-rate (D16), so a speed
    /// change is how many ticks this window runs per interval and nothing in the match knows. A change is allowed
    /// mid-match and is logged here, not recorded in the simulation - a replay is a tick stream.
    pace: Pace,
    /// The tile under the pointer, in tile space.
    cursor: (i32, i32),
    /// **A wall run being dragged** (D156): the first left click starts it, the second places it. `None` when nothing is being
    /// placed, which is every moment except between the key that starts a placement and the second click.
    placement: Option<Placement>,
    /// The same click in **continuous** tile coordinates: what a move order carries (A), so a unit walks to the place the
    /// player pointed at rather than to the centre of the diamond under the pointer.
    cursor_point: (f32, f32),
    /// The pointer in **pixels**, which is what the HUD's speed selector is picked in: the HUD is not on the ground.
    cursor_pixel: (i32, i32),
}

impl App {
    fn new(
        config: Config,
        config_dir: PathBuf,
        seed: u64,
        launch_pack: Option<ruage_data::ContentPack>,
        launch_pack_error: Option<String>,
    ) -> App {
        let tick_hz = config.settings.tick_rate_hz.max(1);
        App {
            config,
            config_dir,
            launch_pack,
            launch_pack_error,
            save_path: save_file(),
            world: None,
            runner: None,
            window: None,
            surface: None,
            context: None,
            camera: Camera::new((960, 720)).centred_on((16.0, 16.0)),
            order: None,
            tick: Duration::from_nanos(1_000_000_000 / u64::from(tick_hz)),
            accumulated: Duration::ZERO,
            last_frame: Instant::now(),
            ticks: 0,
            failed: false,
            seed,
            selection: ui::Selection::new(),
            press_at: None,
            minimap_drag: false,
            last_click: None,
            notice: None,
            menu_open: false,
            menu_hover: None,
            card: Vec::new(),
            card_hover: None,
            bar_hover: None,
            paused: false,
            show_ids: false,
            pace: Pace::new(Speed::One),
            cursor: (0, 0),
            placement: None,
            cursor_point: (0.0, 0.0),
            cursor_pixel: (0, 0),
        }
    }

    /// What is under a tile. The decision lives in `ruage_view::pick_at` so it can be tested without a screen.
    fn pick_entity(&self, tile: (i32, i32)) -> Option<ruage_sim::EntityId> {
        ruage_view::pick_at(self.world.as_ref()?, tile)
    }

    /// A press of the left button selects what is under the pointer (empty space clears the selection); the right button
    /// gives the selection an order. Every order goes through `submit_checked`, so a refusal is reported rather than lost.
    fn click(&mut self, button: winit::event::MouseButton) {
        match button {
            winit::event::MouseButton::Left => {
                // The menu takes the click while it is open: it is modal, and the world under it is not a target.
                if self.menu_open {
                    let (width, height) = self.window.as_ref().map_or((0, 0), |window| {
                        let size = window.inner_size();
                        (size.width, size.height)
                    });
                    match ui::menu_at(self.cursor_pixel, width, height) {
                        Some(0) => {
                            self.menu_open = false;
                            self.menu_hover = None;
                        }
                        // Save closes the menu only when it saved: a refused save keeps the
                        // menu up, so the player is looking at the thing that refused.
                        Some(1) => {
                            if self.save_session() {
                                self.menu_open = false;
                                self.menu_hover = None;
                            }
                        }
                        // Load closes the menu itself, and only once the saved match has
                        // actually replaced this one (`load_session` changes nothing on refusal).
                        Some(2) => {
                            self.load_session();
                        }
                        // **Permanent inspect aid** (register in `docs/next-step.md`): row 3 toggles ids
                        // and stays open, so the label beside it can be seen to change.
                        Some(3) => self.toggle_show_ids(),
                        Some(4) => self.restart(),
                        Some(5) => std::process::exit(0),
                        _ => {}
                    }
                    return;
                }
                // **A placement takes the click before the world does** (D156): the first click starts the run, the second
                // places it. Clicks on the HUD still belong to the HUD, so the ordering below is restored once the pointer is
                // over the bar - the placement is asked only once nothing on the interface has claimed the press.
                // **The HUD's speed selector** is drawn over the world, so a click on it is a click on the HUD and
                // must not also select whatever stands under it.
                let (frame_width, frame_height) = self.frame_size();
                let layout = ui::Layout::of(frame_width, frame_height);
                // **The bar's five buttons**: the menu works, the rest say they are not built. A button that opens
                // nothing and says nothing is the one thing worse than no button.
                if let Some(index) = ui::bar_button_at(self.cursor_pixel, &layout) {
                    match index {
                        0 => {
                            self.menu_open = true;
                            self.menu_hover = None;
                        }
                        _ => {
                            self.notice = Some((
                                format!("{} is not built yet", ui::BAR_LABELS[index]),
                                self.ticks,
                            ));
                        }
                    }
                    return;
                }
                if let Some(speed) = ui::speed_at(self.cursor_pixel, frame_width, frame_height) {
                    self.pace.set(speed);
                    eprintln!("speed -> {}", speed.label());
                    return;
                }
                // The command card next: it is drawn above the panel, so a click on a button is not a click on the ground.
                let (width, height) = self.frame_size();
                if let Some(index) = ui::card_at(self.cursor_pixel, self.card.len(), width, height)
                {
                    self.use_card(index);
                    return;
                }
                // **The minimap next**, for the same reason: it is a picture of the world drawn over the world. A press on it
                // moves the view there and *starts a drag*, so the box can be pushed around by its inside as well as its
                // edge (the owner's note, 2026-11-04) - the pointer keeps deciding where the camera is until release.
                if let Some(tile) = self.minimap_at(self.cursor_pixel) {
                    self.minimap_drag = true;
                    self.camera = self
                        .camera
                        .centred_on((f32::from(tile.0), f32::from(tile.1)));
                    return;
                }
                // **Anything else on the interface is still the interface**: the empty parts of the bars swallow the click
                // rather than selecting whatever is behind them (openaok asks its art's alpha; our layout is the mask).
                if ui::over_hud(self.cursor_pixel, &layout) {
                    return;
                }
                // **A placement owns the map's click** (D156): the first press starts the run, the second places it. Nothing is
                // selected while placing, and an all-red run is not sent - it stays up so the player can drag elsewhere.
                if self.placement.is_some() {
                    self.place_at_cursor();
                    return;
                }
                // Otherwise this is either a click or the start of a box; which one is decided on release.
                self.press_at = Some(self.cursor_pixel);
            }
            winit::event::MouseButton::Right => {
                let (tile, point) = (self.cursor, self.cursor_point);
                self.order_at(tile, point);
            }
            _ => {}
        }
    }

    /// **Start a wall placement** (D156) for the first selected villager.
    ///
    /// Provisional until the villager's build card exists: `B` is the only way in, and the notice says so rather than leaving a
    /// key that works to nobody's knowledge. The *rules* are not provisional - the ghost, the red segments and the line sent are
    /// the tested ones in `ruage_view::placement`.
    fn begin_placement(&mut self) {
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let Some(unit) = world.role_unit("palisade_wall") else {
            self.notice = Some(("this pack names no wall to place".to_owned(), self.ticks));
            return;
        };
        let Some(id) = self.selection.ids.first().copied() else {
            self.notice = Some(("select a villager first".to_owned(), self.ticks));
            return;
        };
        self.placement = Some(Placement::new(ruage_sim::EntityId(id), unit));
        self.notice = Some((
            "wall: left click starts the line, left click again places it".to_owned(),
            self.ticks,
        ));
    }

    /// The map click while a placement is up: start the run, or place it.
    fn place_at_cursor(&mut self) {
        let Some(mut placement) = self.placement.take() else {
            return;
        };
        let tile = self.cursor_tile();
        let command = self
            .world
            .as_ref()
            .and_then(|world| placement.click(world, tile));
        match command {
            None => {
                // Still running (first click) or all red (second): either way the placement stays up.
                self.placement = Some(placement);
            }
            Some(command) => {
                let Some(world) = self.world.as_mut() else {
                    return;
                };
                self.notice = Some(match world.submit_checked(command) {
                    Ok(()) => ("wall ordered".to_owned(), self.ticks),
                    Err(why) => (why.to_string(), self.ticks),
                });
            }
        }
    }

    /// The tile under the pointer, clamped into the map: a click at the edge of the screen is still a tile.
    fn cursor_tile(&self) -> (u16, u16) {
        let (x, y) = self.cursor;
        (
            u16::try_from(x.clamp(0, i32::from(u16::MAX))).unwrap_or(0),
            u16::try_from(y.clamp(0, i32::from(u16::MAX))).unwrap_or(0),
        )
    }

    /// Rebuild the command card from what is selected: one building, the player's own, gives buttons.
    fn refresh_card(&mut self) {
        self.card.clear();
        self.card_hover = None;
        if self.selection.ids.len() != 1 {
            return;
        }
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let id = ruage_sim::EntityId(self.selection.ids[0]);
        for item in world.card(1, id) {
            self.card.push((
                ui::CardButton {
                    name: item.name,
                    costs: item.costs,
                    refusal: item.refusal,
                },
                item.target,
            ));
        }
    }

    /// Send the card's order: train a unit, or research a tech, on the selected building.
    fn use_card(&mut self, index: usize) {
        let Some((_, target)) = self.card.get(index).cloned() else {
            return;
        };
        let Some(building) = self.selection.ids.first().copied() else {
            return;
        };
        let building = ruage_sim::EntityId(building);
        let command = match target {
            ruage_sim::CardTarget::Unit(unit) => ruage_sim::Command::Train { building, unit },
            ruage_sim::CardTarget::Tech(tech) => ruage_sim::Command::Research { building, tech },
        };
        let Some(world) = self.world.as_mut() else {
            return;
        };
        match world.submit_checked(command) {
            Ok(()) => self.notice = None,
            Err(err) => self.notice = Some((err.to_string(), self.ticks)),
        }
        // The card says what the *next* button does: a queue may now be full, or the money gone.
        self.refresh_card();
    }

    /// The tile under a pixel on the minimap, **clamped to the map**: the pointer can leave the box mid-drag, and the camera
    /// should follow it to the edge rather than stop.
    fn minimap_at_clamped(&self, pixel: (i32, i32)) -> Option<(u16, u16)> {
        let (width, height) = self.frame_size();
        let (map_width, map_height) = (self.config.map.width, self.config.map.height);
        let (x, y, w, h) = ui::minimap_rect(width, height, map_width, map_height);
        if w == 0 || h == 0 {
            return None;
        }
        let clamp =
            |value: i32, low: i32, span: u32| value.clamp(low, low + span.saturating_sub(1) as i32);
        ui::minimap_tile(
            (clamp(pixel.0, x, w), clamp(pixel.1, y, h)),
            (x, y, w, h),
            map_width,
            map_height,
        )
    }

    /// Which map tile a pixel on the minimap means, if it is on the minimap at all.
    fn minimap_at(&self, pixel: (i32, i32)) -> Option<(u16, u16)> {
        let (width, height) = self.frame_size();
        let (map_width, map_height) = (self.config.map.width, self.config.map.height);
        let rect = ui::minimap_rect(width, height, map_width, map_height);
        ui::minimap_tile(pixel, rect, map_width, map_height)
    }

    /// The frame's size in pixels, or zero before the window exists.
    fn frame_size(&self) -> (u32, u32) {
        self.window.as_ref().map_or((0, 0), |window| {
            let size = window.inner_size();
            (size.width, size.height)
        })
    }

    /// The left button came up: a box if the pointer travelled, a click if it did not, a double-click if it landed in the
    /// same place twice in half a second.
    fn release(&mut self) {
        // Releasing anywhere ends a minimap drag, even off the box: the pointer is no longer holding the view.
        self.minimap_drag = false;
        let Some(from) = self.press_at.take() else {
            return;
        };
        // A press that began on the interface is not a box over the world, even if the pointer left it.
        let (frame_width, frame_height) = self.frame_size();
        if ui::over_hud(from, &ui::Layout::of(frame_width, frame_height)) {
            return;
        }
        let to = self.cursor_pixel;
        let travelled = (to.0 - from.0).abs() > 4 || (to.1 - from.1).abs() > 4;
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let snapshot = Snapshot::of(world, &self.config.map, 1);
        let camera = self.camera;
        if travelled {
            self.selection.band(&snapshot, &camera, from, to);
            self.last_click = None;
            self.refresh_card();
            return;
        }
        let twice = self.last_click.is_some_and(|(when, at)| {
            when.elapsed() < std::time::Duration::from_millis(400)
                && (at.0 - to.0).abs() <= 4
                && (at.1 - to.1).abs() <= 4
        });
        if twice {
            self.selection.double_click(&snapshot, &camera, to);
            self.last_click = None;
        } else {
            self.selection.click(&snapshot, &camera, to);
            self.last_click = Some((Instant::now(), to));
        }
        // The card belongs to the selection: a new selection is a new set of buttons.
        self.refresh_card();
    }

    /// Send the selected units an order at a tile: gather from a resource, attack a living thing, otherwise walk. This is
    /// the same `Command` a test submits through `World::submit_checked`, so nothing here can reach a state a test cannot.
    fn order_at(&mut self, tile: (i32, i32), point: (f32, f32)) {
        self.order = Some(point);
        // Pick first, borrow mutably second: picking reads the world, ordering writes it.
        let target = self.pick_entity(tile);
        let target_kind = self
            .world
            .as_ref()
            .and_then(|world| target.and_then(|id| world.entity(id)))
            .map(|entity| entity.kind);
        // **A walk names what it was aimed at** (D286): a click on a building or on one of our own units is an order *about
        // that object*, which is what ends the walk on contact in the original (*"That collision is with our target, so we're
        // done"*). A click on a resource or an enemy has its own command above, and a click on the ground names nothing.
        let walk_target = match target_kind {
            Some(ruage_sim::EntityKind::Building) => target,
            Some(ruage_sim::EntityKind::Unit) => target.filter(|id| {
                self.world
                    .as_ref()
                    .and_then(|world| world.entity(*id))
                    .is_some_and(|entity| entity.player == 1)
            }),
            _ => None,
        };
        let Some(world) = self.world.as_mut() else {
            return;
        };
        let selected: Vec<ruage_sim::EntityId> = self
            .selection
            .ids
            .iter()
            .map(|id| ruage_sim::EntityId(*id))
            .collect();
        for id in selected {
            let Some(entity) = world.entity(id) else {
                continue;
            };
            if entity.player != 1 || entity.kind != ruage_sim::EntityKind::Unit {
                continue;
            }
            let command = match (target, target_kind) {
                (Some(node), Some(ruage_sim::EntityKind::Resource(_))) => {
                    ruage_sim::Command::Gather { villager: id, node }
                }
                (Some(foe), Some(_))
                    if world.entity(foe).is_some_and(|e| e.player != 1 && e.hp > 0) =>
                {
                    ruage_sim::Command::Attack {
                        attacker: id,
                        target: foe,
                    }
                }
                _ => {
                    // **The point, not the tile** (A): the engine's movement is free of the grid, so a walk order carries
                    // where the player pointed. A tile would put the unit on a centre it never clicked.
                    let scale = world.scale();
                    #[allow(clippy::cast_possible_truncation)]
                    let raw = |value: f32| (f64::from(value) * scale as f64).round() as i64;
                    ruage_sim::Command::WalkTo {
                        target: walk_target,
                        unit: id,
                        to: (
                            ruage_fixed::Fixed::from_raw(raw(point.0)),
                            ruage_fixed::Fixed::from_raw(raw(point.1)),
                        ),
                    }
                }
            };
            // A refused order is shown twice over: in the window's title (for a log) and **in the HUD** (for the player,
            // who is not reading titles). This is how a player learns why nothing happened.
            match world.submit_checked(command) {
                Ok(()) => self.notice = None,
                Err(err) => {
                    if let Some(window) = self.window.as_ref() {
                        window.set_title(&format!("ruage - refused: {err}"));
                    }
                    self.notice = Some((err.to_string(), self.ticks));
                    self.order = None;
                }
            }
        }
    }

    /// **Permanent inspect aid** (register in `docs/next-step.md`): flip the unit-id overlay and say so in
    /// the HUD. One helper for the `I` key and menu row 3, so the notice cannot disagree with the state.
    fn toggle_show_ids(&mut self) {
        self.show_ids = !self.show_ids;
        // **Redraw now**: outside a running match (paused, or the menu open) no tick runs to trigger the
        // accumulator's redraw, so without this the label would describe the old state until the OS happens
        // to repaint - exactly in the frozen moments this aid is toggled in.
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
        self.notice = Some((
            if self.show_ids {
                "unit ids on".to_owned()
            } else {
                "unit ids off".to_owned()
            },
            self.ticks,
        ));
    }

    /// **The one save slot** (register in `docs/next-step.md`): write this match - world
    /// and runner schedule together, as a `SavedSession` - to `saves/save.state`, and
    /// pause. Returns whether a save was written.
    ///
    /// The write is verified before it lands: the bytes are read back through
    /// `World::from_state` and must hash as this world does, so a save that would
    /// not load as this match is refused here instead of discovered at load time.
    /// The pack is checked against launch first (`session_pack_refusal`): a pack
    /// edited since launch, or one carrying overrides the window never loaded,
    /// refuses outright rather than stamping a fresh identity over this match.
    fn save_session(&mut self) -> bool {
        let saved = self.save_now();
        // **A refusal is also logged**: the HUD notice is the player's copy, this is
        // the terminal's, and a save that refused silently from the keyboard looks
        // exactly like a save that did nothing. Success already eprintlns in
        // `save_now`, so only the refusal path prints here.
        if !saved && let Some((notice, _)) = self.notice.as_ref() {
            eprintln!("{notice}");
        }
        // **Redraw now**: outside a running match (paused, or the menu open) no tick
        // runs to trigger the accumulator's redraw, so without this the notice —
        // success or refusal alike — would not appear until the match resumes.
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
        saved
    }

    fn save_now(&mut self) -> bool {
        let (Some(world), Some(runner)) = (self.world.as_ref(), self.runner.as_ref()) else {
            self.notice = Some(("nothing to save yet".to_owned(), self.ticks));
            return false;
        };
        let pack = match ruage_data::ContentPack::load(&self.config_dir) {
            Ok(pack) => pack,
            Err(err) => {
                self.notice = Some((format!("save refused: {err}"), self.ticks));
                return false;
            }
        };
        // **The pack this match was seeded under, or a refusal**: a fresh pack is
        // stamped over this world by `World::state`, so if the files changed since
        // launch (or carry overrides the window never loaded) the save would name
        // a pack this match is not playing.
        if let Some(refusal) = ruage_view::session_pack_refusal(
            &pack,
            self.launch_pack.as_ref(),
            self.launch_pack_error.as_deref(),
        ) {
            self.notice = Some((format!("save refused: {refusal}"), self.ticks));
            return false;
        }
        let bytes = match world.state(&pack) {
            Ok(bytes) => bytes,
            Err(err) => {
                self.notice = Some((format!("save refused: {err}"), self.ticks));
                return false;
            }
        };
        // **Verify before writing**: a file that does not read back as this match has
        // not been saved, however completely it was written.
        match World::from_state(&pack, &bytes) {
            Ok(loaded) if loaded.state_hash() == world.state_hash() => {}
            Ok(_) => {
                self.notice = Some((
                    "save refused: the written state does not read back as this match".to_owned(),
                    self.ticks,
                ));
                return false;
            }
            Err(err) => {
                self.notice = Some((format!("save refused: {err}"), self.ticks));
                return false;
            }
        }
        let tick = world.tick();
        let session = SavedSession {
            version: SAVED_SESSION_VERSION,
            tick,
            world: bytes,
            runner: Some(runner.checkpoint()),
            bare: false,
        };
        let encoded = match session.encode() {
            Ok(encoded) => encoded,
            Err(err) => {
                self.notice = Some((format!("save refused: {err}"), self.ticks));
                return false;
            }
        };
        // **Written beside the slot, then renamed over it**: a crash or a full
        // disk mid-write must leave the previous save intact, not a torn one.
        let path = self.save_path.clone();
        let tmp = save_tmp_for(&path);
        if let Some(dir) = path.parent()
            && let Err(err) = std::fs::create_dir_all(dir)
        {
            self.notice = Some((
                format!("save refused: {err} ({})", dir.display()),
                self.ticks,
            ));
            return false;
        }
        if let Err(err) = std::fs::write(&tmp, encoded) {
            let _ = std::fs::remove_file(&tmp);
            self.notice = Some((
                format!("save refused: {err} ({})", tmp.display()),
                self.ticks,
            ));
            return false;
        }
        if let Err(err) = std::fs::rename(&tmp, &path) {
            let _ = std::fs::remove_file(&tmp);
            self.notice = Some((
                format!("save refused: {err} ({})", path.display()),
                self.ticks,
            ));
            return false;
        }
        self.paused = true;
        let line = format!("saved tick {tick} -> {}", path.display());
        eprintln!("{line}");
        self.notice = Some((line, self.ticks));
        true
    }

    /// **Load the one save slot** (register in `docs/next-step.md`): replace this match
    /// with the saved session at `saves/save.state`, landed paused. Returns whether a
    /// match was loaded.
    ///
    /// Transactional: the file is decoded, the world loaded, the tick cross-checked
    /// against the envelope and the runner restored *before* anything in this `App`
    /// changes, so a refused load leaves the current match exactly as it was. Bare
    /// world files (`--state-out`, world-only) are refused: `--state-in` reads those
    /// headless, but only a session save carries the runner's schedule a window
    /// match resumes by. Camera, pace and the unit-id setting survive a load;
    /// everything that named the old match (selection, card, order, placement) is
    /// cleared.
    fn load_session(&mut self) -> bool {
        let loaded = self.load_now();
        // **Redraw now** (`save_session`): a load runs while paused or under the menu,
        // where no tick runs to trigger the accumulator's redraw.
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
        loaded
    }

    fn load_now(&mut self) -> bool {
        let path = self.save_path.clone();
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                self.notice = Some((
                    format!("no save found at {} - load refused", path.display()),
                    self.ticks,
                ));
                return false;
            }
            Err(err) => {
                self.notice = Some((
                    format!("load refused: {err} ({})", path.display()),
                    self.ticks,
                ));
                return false;
            }
        };
        let session = match SavedSession::decode(&bytes) {
            Ok(session) => session,
            Err(err) => {
                // **The path, always**: a refusal that does not say which file it
                // refused sends the player hunting through the wrong directory.
                self.notice = Some((
                    format!("load refused: {err} ({})", path.display()),
                    self.ticks,
                ));
                return false;
            }
        };
        let Some(checkpoint) = session.runner.as_ref() else {
            self.notice = Some((
                format!(
                    "load refused: {} is a bare world file with no runner schedule; bare world \
                     files are headless-only (--state-in reads them), and a window load needs \
                     a session save",
                    path.display()
                ),
                self.ticks,
            ));
            return false;
        };
        let pack = match ruage_data::ContentPack::load(&self.config_dir) {
            Ok(pack) => pack,
            Err(err) => {
                self.notice = Some((format!("load refused: {err}"), self.ticks));
                return false;
            }
        };
        // **The same launch check as save** (`save_now`): a pack edited since
        // launch is not the pack this window is playing, so neither writing a
        // session under it nor reading one back through it can be this match.
        if let Some(refusal) = ruage_view::session_pack_refusal(
            &pack,
            self.launch_pack.as_ref(),
            self.launch_pack_error.as_deref(),
        ) {
            self.notice = Some((format!("load refused: {refusal}"), self.ticks));
            return false;
        }
        let world = match World::from_state(&pack, &session.world) {
            Ok(world) => world,
            Err(err) => {
                self.notice = Some((
                    format!("load refused: {err} ({})", path.display()),
                    self.ticks,
                ));
                return false;
            }
        };
        if session.tick != world.tick() {
            self.notice = Some((
                format!(
                    "load refused: corrupt save - the envelope says tick {} but the world \
                     inside is at tick {} ({})",
                    session.tick,
                    world.tick(),
                    path.display()
                ),
                self.ticks,
            ));
            return false;
        }
        let mut runner = match Runner::new(&self.config.scenario, world.tick_rate_hz()) {
            Ok(runner) => runner,
            Err(err) => {
                self.notice = Some((
                    format!("load refused: {err} ({})", path.display()),
                    self.ticks,
                ));
                return false;
            }
        };
        if let Err(err) = runner.restore_checkpoint(checkpoint) {
            self.notice = Some((
                format!("load refused: {err} ({})", path.display()),
                self.ticks,
            ));
            return false;
        }
        // Everything succeeded: only now does the current match go. The camera, the
        // pace and the unit-id setting are the player's, not the match's, and stay.
        let tick = world.tick();
        self.world = Some(world);
        self.runner = Some(runner);
        self.selection.clear();
        self.card.clear();
        self.card_hover = None;
        self.order = None;
        self.placement = None;
        self.press_at = None;
        self.last_click = None;
        self.minimap_drag = false;
        self.menu_open = false;
        self.menu_hover = None;
        self.paused = true;
        self.accumulated = Duration::ZERO;
        self.failed = false;
        self.ticks = tick;
        self.notice = Some((format!("loaded tick {tick}"), tick));
        true
    }

    /// How long a refusal stays on the panel: three seconds at the world's own tick rate.
    fn notice_ticks(&self) -> u64 {
        u64::from(
            self.world
                .as_ref()
                .map_or(30, ruage_sim::World::tick_rate_hz),
        ) * 3
    }

    /// Start the match again from tick zero: a new world from the same config and seed, an empty selection, and the menu
    /// closed. The seed is the config's, so "restart" is reproducible and two restarts of one match are the same match.
    fn restart(&mut self) {
        self.card.clear();
        self.card_hover = None;
        self.world = None;
        self.runner = None;
        self.ticks = 0;
        self.accumulated = Duration::ZERO;
        self.selection.clear();
        self.press_at = None;
        self.last_click = None;
        self.notice = None;
        self.order = None;
        self.menu_open = false;
        self.menu_hover = None;
        eprintln!("restart: seed {}", self.seed);
    }

    /// One simulation tick. The world is seeded on the first call, so a failure to seed is a failure to start rather than
    /// a blank window that never explains itself.
    fn step(&mut self) -> Result<(), String> {
        if self.world.is_none() {
            let mut world =
                World::new(&self.config.settings, self.seed).map_err(|err| err.to_string())?;
            world
                .seed_from(&self.config.map, &self.config.economy, &self.config.units)
                .map_err(|err| err.to_string())?;
            world
                .load_resources(&self.config.resources)
                .map_err(|err| err.to_string())?;
            world.load_combat(&self.config.combat);
            world
                .load_research(&self.config.techs, &self.config.effects)
                .map_err(|err| err.to_string())?;
            world
                .load_civs(&self.config.civs)
                .map_err(|err| err.to_string())?;
            world.apply_policy(&self.config.scenario.policy);
            let runner = Runner::new(&self.config.scenario, world.tick_rate_hz())
                .map_err(|err| err.to_string())?;
            self.world = Some(world);
            self.runner = Some(runner);
        }
        let world = self.world.as_mut().ok_or("the world was not seeded")?;
        // Rules before the tick: the scenario's steps and the personality's rules are due against the state the last
        // tick left, exactly as the headless runner applies them.
        if let Some(runner) = self.runner.as_mut() {
            runner.due(world);
        }
        world.step().map_err(|err| err.to_string())?;
        self.ticks += 1;
        Ok(())
    }

    /// Put the current world on the surface. Cheap enough to run every frame: it is one blit of a 960x720 buffer.
    fn draw(&mut self) {
        // Read the HUD's own state **before** the world and the surface are borrowed mutably below.
        let notice_ticks = self.notice_ticks();
        let notice = self
            .notice
            .as_ref()
            .filter(|(_, at)| self.ticks.saturating_sub(*at) < notice_ticks)
            .map(|(text, _)| text.clone());
        let (menu_open, menu_hover) = (self.menu_open, self.menu_hover);
        // **Permanent inspect aid** state for the menu row (register in `docs/next-step.md`).
        let show_ids = self.show_ids;
        // **The help line**: what the pointer is over, in words the interface already has - a button's name and price, or
        // why it would be refused. openaok's `SetWorldHint`, and the cheapest teaching device in the interface.
        let help = self.card_hover.and_then(|index| {
            self.card.get(index).map(|(button, _)| {
                let mut line = format!(
                    "{} x{}",
                    button.name.to_uppercase(),
                    button.costs.len().max(1)
                );
                if let Some(refusal) = &button.refusal {
                    line = format!("{} - {}", button.name.to_uppercase(), refusal);
                }
                let _ = &mut line;
                line
            })
        });
        let bar_hover = self.bar_hover;
        let (Some(world), Some(surface), Some(window)) = (
            self.world.as_ref(),
            self.surface.as_mut(),
            self.window.as_ref(),
        ) else {
            return;
        };
        let size = window.inner_size();
        let (width, height) = (size.width.max(1), size.height.max(1));
        // The camera is **state**: a resize changes what it looks through, never where it is. Rebuilding it here
        // re-centred it on a fixed tile every frame, which looks harmless until there is a pan or a zoom key - and then
        // neither can ever work (`Camera::resized`, pinned by `resizing_the_window_keeps_the_camera_on_its_tile`).
        self.camera.resized((width, height));
        let snapshot = Snapshot::of(world, &self.config.map, 1);
        // Selection rings, health bars and the last order's marker are `ruage_view`'s work, not the binary's: a marker
        // nobody can test is a marker that is wrong for a month without anyone noticing.
        let selected: Vec<u32> = self.selection.ids.clone();
        // **What each building actually blocks** (D161): the town centre's yard is walkable, and painting the whole footprint as
        // wall is what made a villager standing in it look like a villager inside the building.
        let solids = ruage_view::solids_of(world, &snapshot);
        // **`RUAGE_DEBUG_TILES=1`**: once a second, every unit's tile and whether the walk grid accepts it, plus every building's
        // solid mask. A report of "a unit is inside a building" then arrives as data instead of as a picture, which is what three
        // rounds of screenshots could not settle (D163).
        if std::env::var("RUAGE_DEBUG_TILES").is_ok()
            && world.tick() % u64::from(world.tick_rate_hz()) == 0
        {
            for entity in world.entities() {
                if entity.kind != ruage_sim::EntityKind::Unit {
                    continue;
                }
                let tile = world.tile_of_position(entity.position);
                eprintln!(
                    "DBG tick={} unit={} tile={:?} walkable={} pos=({},{})",
                    world.tick(),
                    entity.id.0,
                    tile,
                    world.tile_walkable(tile.0, tile.1),
                    entity.position.0.raw(),
                    entity.position.1.raw()
                );
            }
            for entity in world.entities() {
                if entity.kind != ruage_sim::EntityKind::Building {
                    continue;
                }
                let tile = world.tile_of_position(entity.position);
                eprintln!(
                    "DBG tick={} building={} unit={:?} tile={:?} mask={:?}",
                    world.tick(),
                    entity.id.0,
                    entity.unit,
                    tile,
                    solids.get(&entity.id.0)
                );
            }
        }
        let mut frame = render_with_solids_and(
            &snapshot,
            &self.camera,
            &Highlights {
                selected: &selected,
                order: self.order,
                // **Permanent inspect aid** pass-through (register in `docs/next-step.md`).
                show_ids: self.show_ids,
            },
            &solids,
        );
        // **The placement ghost, over the ground and under the interface** (D156): green where the wall can stand, red where it
        // cannot. Drawn from the same `segments` the second click sends, so what the player sees is what is ordered.
        if let Some(placement) = self.placement.as_ref() {
            let segments = placement.segments(world);
            draw_placement(&mut frame, &self.camera, &segments);
        }
        // The HUD reads the same snapshot the picture was drawn from - stock, population - so what it reports cannot
        // drift from what is on the screen (D74).
        let mut hud = ui::Hud::of_selected(&snapshot, &self.config.resources, &selected);
        // **The pack names what is selected.** The view has no vocabulary of its own (D17): the window asks the
        // simulation, which holds the economy's `[role]` table.
        for row in &mut hud.selected {
            // **The job first** (D121): a villager on berries is a Forager, on a farm a Farmer, and the words come from
            // `jobs.toml` - content names the job, the engine only says which target he is working on. With no job, the
            // pack's role for the unit; with no role, the row's own word (a node's column).
            let job = world
                .work_target(ruage_sim::EntityId(row.id))
                .and_then(|target| {
                    let column = target
                        .column
                        .and_then(|slot| self.config.resources.name(slot));
                    self.config
                        .jobs
                        .name_for(target.role.as_deref(), column)
                        .map(str::to_owned)
                });
            let role = row.unit.and_then(|unit| world.role_name(unit));
            let fallback = if row.unit.is_some() {
                format!("unit {}", row.unit.unwrap_or(0))
            } else {
                "resource".to_owned()
            };
            row.name = ruage_view::label_for(job, role, fallback);
        }
        // A refusal stays on the panel for three seconds of match time: long enough to read, short enough that it does not
        // become furniture.
        hud.notice = notice;
        hud.help = help;
        hud.bar_hover = bar_hover;
        // The minimap's box is the camera's own view, so the picture of where the player is looking comes from the camera.
        hud.view = Some(self.camera.visible_corners());
        ui::hud(&mut frame, &hud, &snapshot, self.pace.speed());
        let buttons: Vec<ui::CardButton> =
            self.card.iter().map(|(button, _)| button.clone()).collect();
        if !buttons.is_empty() {
            ui::draw_card(&mut frame, &buttons, width, height, self.card_hover);
        }
        if menu_open {
            ui::draw_menu(&mut frame, width, height, menu_hover, show_ids);
        }
        // `softbuffer` wants non-zero dimensions; a minimised window has none, and drawing nothing is correct there.
        let (Some(w), Some(h)) = (
            std::num::NonZeroU32::new(width),
            std::num::NonZeroU32::new(height),
        ) else {
            return;
        };
        if surface.resize(w, h).is_err() {
            return;
        }
        let Ok(mut buffer) = surface.buffer_mut() else {
            return;
        };
        // `Frame` is RGBA bytes; `softbuffer` wants 0x00RRGGBB words.
        let texels = (width as usize) * (height as usize);
        for index in 0..texels.min(buffer.len()).min(frame.pixels.len() / 4) {
            let p = index * 4;
            buffer[index] = u32::from(frame.pixels[p]) << 16
                | u32::from(frame.pixels[p + 1]) << 8
                | u32::from(frame.pixels[p + 2]);
        }
        // Anything the frame does not cover is cleared: a window bigger than the rasteriser's buffer would otherwise show
        // whatever the previous resize left behind.
        if buffer.len() > texels {
            buffer[texels..].fill(0);
        }
        let _ = buffer.present();
        window.set_title(&format!(
            "ruage - tick {} ({:.1} s) - {} speed{} - {} entities - {} selected{}",
            self.ticks,
            self.ticks as f64 / f64::from(self.config.settings.tick_rate_hz.max(1)),
            self.pace.speed().label(),
            if self.paused { " (paused)" } else { "" },
            world.entities().len(),
            self.selection.ids.len(),
            if self.failed { " - STOPPED" } else { "" }
        ));
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // Some platforms resume more than once; a second window would leak the first and leave two surfaces drawing.
        if self.window.is_some() {
            return;
        }
        // **16:9 to start with.** The interface is anchored, so any width works; a 4:3 window on a widescreen monitor was
        // the one shape the HUD never had to prove itself in, and F11 goes borderless fullscreen for the rest.
        let attributes = Window::default_attributes()
            .with_title("ruage")
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 720.0));
        let window = match event_loop.create_window(attributes) {
            Ok(window) => std::rc::Rc::new(window),
            Err(err) => {
                eprintln!("window: {err}");
                event_loop.exit();
                return;
            }
        };
        let context = match softbuffer::Context::new(window.clone()) {
            Ok(context) => context,
            Err(err) => {
                eprintln!("softbuffer context: {err}");
                event_loop.exit();
                return;
            }
        };
        let surface = match softbuffer::Surface::new(&context, window.clone()) {
            Ok(surface) => surface,
            Err(err) => {
                eprintln!("softbuffer surface: {err}");
                event_loop.exit();
                return;
            }
        };
        self.context = Some(context);
        self.surface = Some(surface);
        self.window = Some(window);
        // The loop never sleeps: the accumulator decides how much work a frame carries, so a slow frame catches up
        // instead of slowing the match down.
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + self.tick));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match event.logical_key {
                    // Escape is the menu, not the end of the match: quitting the process because somebody pressed Escape
                    // is how a player loses a game they were winning.
                    Key::Named(NamedKey::Escape) => {
                        // **A placement is cancelled before the menu opens** (D156): Escape is "never mind" first, and a menu
                        // over a live ghost is two ways to say it at once.
                        if self.placement.take().is_some() {
                            self.notice = Some(("placement cancelled".to_owned(), self.ticks));
                        } else {
                            self.menu_open = !self.menu_open;
                            self.menu_hover = None;
                        }
                    }
                    // F11 is borderless fullscreen, on whatever screen the window is on: the layout is anchored, so a
                    // 21:9 monitor is a longer middle rather than a broken interface.
                    Key::Named(NamedKey::F11) => {
                        if let Some(window) = self.window.as_ref() {
                            let fullscreen = window.fullscreen().is_some();
                            window.set_fullscreen(if fullscreen {
                                None
                            } else {
                                Some(winit::window::Fullscreen::Borderless(None))
                            });
                        }
                    }
                    // Space freezes the match, not the window: the camera and the picture stay live.
                    Key::Named(NamedKey::Space) => {
                        self.paused = !self.paused;
                        self.accumulated = Duration::ZERO;
                    }
                    // Arrows pan in the direction the **screen** moves, not the grid's: the map is a diamond, so a tile
                    // step would move the picture diagonally (the owner's report, 2026-11-03). A held key autorepeats,
                    // which is the pan.
                    Key::Named(NamedKey::ArrowLeft) => self.camera.scroll_screen((-1.0, 0.0)),
                    Key::Named(NamedKey::ArrowRight) => self.camera.scroll_screen((1.0, 0.0)),
                    Key::Named(NamedKey::ArrowUp) => self.camera.scroll_screen((0.0, -1.0)),
                    Key::Named(NamedKey::ArrowDown) => self.camera.scroll_screen((0.0, 1.0)),
                    // 1..5 are the speed keys, the same five the HUD selector shows. A change is allowed mid-match and
                    // logged here: it is how fast this window watches, not something the match contains.
                    Key::Character(ref key) => {
                        // With the menu open the keys are the menu's: S saves, L loads, R restarts, Q quits,
                        // Escape (above) resumes.
                        // **Permanent inspect aid** (register in `docs/next-step.md`): `I` toggles the unit-id
                        // overlay here too, and stays in the menu so the row's label can be seen to change.
                        if self.menu_open {
                            match key.as_str() {
                                "s" | "S" => {
                                    if self.save_session() {
                                        self.menu_open = false;
                                        self.menu_hover = None;
                                    }
                                }
                                "l" | "L" => {
                                    self.load_session();
                                }
                                "r" | "R" => self.restart(),
                                "q" | "Q" => event_loop.exit(),
                                "i" | "I" => self.toggle_show_ids(),
                                _ => {}
                            }
                            return;
                        }
                        // **Permanent inspect aid** (register in `docs/next-step.md`): `I` toggles the
                        // unit-id overlay and says so in the HUD notice.
                        if key.as_str().eq_ignore_ascii_case("i") {
                            self.toggle_show_ids();
                            return;
                        }
                        // **S quicksaves** (and pauses, inside `save_session`): the one slot,
                        // `saves/save.state`. Load is deliberately **not** a global key — it
                        // replaces the match, and a stray keypress must not be able to do that;
                        // it lives in the menu (row 2, `L` there) where pressing it is a choice.
                        if key.as_str().eq_ignore_ascii_case("s") {
                            self.save_session();
                            return;
                        }
                        // **B places a wall** (D156): provisional until the villager's build card exists, and the notice says
                        // so. Every other building still has no way in from the interface.
                        if key.as_str().eq_ignore_ascii_case("b") {
                            self.begin_placement();
                            return;
                        }
                        if let Some(index) = key
                            .as_str()
                            .parse::<usize>()
                            .ok()
                            .filter(|index| (1..=5).contains(index))
                        {
                            let speed = Speed::ALL[index - 1];
                            self.pace.set(speed);
                            eprintln!("speed -> {}", speed.label());
                        }
                    }
                    _ => {}
                }
            }
            // The wheel is the zoom: three levels, a notch each, and the tile under the cursor stays where it is.
            WindowEvent::MouseWheel { delta, .. } => match delta {
                MouseScrollDelta::LineDelta(_, up) if up > 0.0 => self.camera.zoom_in(),
                MouseScrollDelta::LineDelta(_, down) if down < 0.0 => self.camera.zoom_out(),
                _ => {}
            },
            WindowEvent::CursorMoved { position, .. } => {
                let pixel = (position.x as i32, position.y as i32);
                // **A drag on the minimap keeps the camera under the pointer**, clamped to the map's edge so a fast mouse
                // that leaves the box does not stop the drag half way.
                if self.minimap_drag
                    && let Some(tile) = self.minimap_at_clamped(pixel)
                {
                    self.camera = self
                        .camera
                        .centred_on((f32::from(tile.0), f32::from(tile.1)));
                }
                self.cursor = self.camera.pick(pixel);
                // **The world point** (D273): `pick_point` is the projection's tile space, half a tile off a simulation position.
                self.cursor_point = self.camera.world_point(pixel);
                self.cursor_pixel = pixel;
                // **The ghost follows the pointer** (D156): before the first click there is no run, and `hover` says nothing.
                let tile = self.cursor_tile();
                if let Some(placement) = self.placement.as_mut() {
                    placement.hover(tile);
                }
                let (width, height) = self.frame_size();
                let layout = ui::Layout::of(width, height);
                if self.menu_open {
                    self.menu_hover = ui::menu_at(pixel, width, height);
                } else {
                    self.card_hover = ui::card_at(pixel, self.card.len(), width, height);
                    self.bar_hover = ui::bar_button_at(pixel, &layout);
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button,
                ..
            } => self.click(button),
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: winit::event::MouseButton::Left,
                ..
            } => self.release(),
            WindowEvent::RedrawRequested => self.draw(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        self.accumulated += now - self.last_frame;
        self.last_frame = now;
        // Catch up at most a second of ticks in one frame: a debugger pause should not fast-forward the match.
        let ceiling = self.tick * 20;
        if self.accumulated > ceiling {
            self.accumulated = ceiling;
        }
        let mut ran = false;
        // **The menu stops the clock** as well as the space bar: a menu the match runs under is a menu nobody can read.
        while self.accumulated >= self.tick && !self.failed && !self.paused && !self.menu_open {
            self.accumulated -= self.tick;
            // Speed is *ticks per interval*, not a shorter interval: the simulation's notion of a tick never changes, which
            // is why a fast window session and a headless run still agree on every tick boundary.
            // `Pace` carries the fraction, so 1.5x runs 1, 2, 1, 2 ticks: the simulation's tick never changes, only how
            // many of them an interval runs.
            let ticks_this_interval_target = self.pace.ticks();
            let mut ticks_this_interval = 0;
            while ticks_this_interval < ticks_this_interval_target && !self.failed {
                ticks_this_interval += 1;
                if let Err(err) = self.step() {
                    eprintln!("step: {err}");
                    self.failed = true;
                    if let Some(window) = self.window.as_ref() {
                        window.set_title(&format!("ruage - stopped: {err}"));
                    }
                }
            }
            ran = true;
        }
        // The next wake-up is when the next tick is due, not "immediately": a poll loop here is a core spent idling.
        _event_loop.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + self.tick.saturating_sub(self.accumulated),
        ));
        if let (true, Some(window)) = (ran, self.window.as_ref()) {
            window.request_redraw();
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config_dir = PathBuf::from(args.first().cloned().unwrap_or_else(|| "config".to_owned()));
    let config = match load(&config_dir) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::FAILURE;
        }
    };
    let event_loop = match EventLoop::new() {
        Ok(event_loop) => event_loop,
        Err(err) => {
            eprintln!("event loop: {err}");
            return ExitCode::FAILURE;
        }
    };
    let seed: u64 = args
        .iter()
        .position(|arg| arg == "--seed")
        .and_then(|at| args.get(at + 1))
        .and_then(|value| value.parse().ok())
        .unwrap_or(7);
    // The launch pack, for the save slot's drift check. A failure here does not
    // stop the window opening - `load` above already read the tables it plays -
    // it only makes save/load refuse, naming the error (`launch_pack`).
    let (launch_pack, launch_pack_error) = launch_pack(&config_dir);
    let mut app = App::new(config, config_dir, seed, launch_pack, launch_pack_error);
    if let Err(err) = event_loop.run_app(&mut app) {
        eprintln!("run: {err}");
        return ExitCode::FAILURE;
    }
    println!("ticks={}", app.ticks);
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config_dir() -> Option<PathBuf> {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("config");
        if dir.join("gamedata/units.toml").exists() {
            Some(dir)
        } else {
            None
        }
    }

    fn notice_text(app: &App) -> String {
        app.notice
            .as_ref()
            .map(|(text, _)| text.clone())
            .unwrap_or_default()
    }

    /// Removes the test's temp slot when the test ends - by passing or by
    /// panicking - so a failed run leaves no temp debris behind. Construction
    /// sweeps first, so debris from an interrupted earlier run goes too.
    struct SlotCleanup {
        path: PathBuf,
        tmp: PathBuf,
    }

    impl SlotCleanup {
        fn new(path: PathBuf) -> SlotCleanup {
            let cleanup = SlotCleanup {
                tmp: save_tmp_for(&path),
                path,
            };
            cleanup.sweep();
            cleanup
        }

        fn sweep(&self) {
            // **Guard first, delete second**: the assert must precede every removal,
            // or a future caller passing a real slot loses the save before the panic.
            // Strictly *under* the temp root, never the root itself.
            if let Some(dir) = self.path.parent() {
                let temp = std::env::temp_dir();
                assert!(
                    dir.starts_with(&temp) && dir != temp,
                    "SlotCleanup must only sweep a directory under the temp root, got {}",
                    dir.display()
                );
            }
            let _ = std::fs::remove_file(&self.path);
            let _ = std::fs::remove_file(&self.tmp);
            // The test owns its whole temp directory, so taking it recursively
            // cannot touch a developer's real slot across the tree.
            if let Some(dir) = self.path.parent() {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
    }

    impl Drop for SlotCleanup {
        fn drop(&mut self) {
            self.sweep();
        }
    }

    /// **The window's save/load, end to end, headless.** One sequential pass over
    /// the one (temp) slot:
    /// refused-with-nothing, save, step away, load back to the saved tick and
    /// hash, then each refusal - a bare world file, a corrupt envelope, a
    /// missing file - leaving the match it refused to replace (tick, hash,
    /// selection, menu) exactly as it was.
    #[test]
    fn save_and_load_round_trip_through_the_one_slot() {
        let Some(config_dir) = test_config_dir() else {
            eprintln!("skipping: generated data absent (D8)");
            return;
        };
        // A temp slot, never the production one: cargo runs this test with the
        // package dir as cwd, and sweeping `crates/view/saves/` could delete a
        // developer's real save that happens to live there.
        let dir =
            std::env::temp_dir().join(format!("ruage-window-slot-test-{}", std::process::id()));
        let path = dir.join("save.state");
        let tmp = save_tmp_for(&path);
        let slot_display = path.display().to_string();
        // Sweeps whatever a previous interrupted run left behind, and again on
        // drop - passing or panicking both leave the tree clean.
        let _cleanup = SlotCleanup::new(path.clone());

        let config = load(&config_dir).expect("the window config loads");
        // Mirroring `main`: the launch pack, captured for the drift check.
        let (launch_pack, launch_pack_error) = launch_pack(&config_dir);
        let mut app = App::new(
            config,
            config_dir.clone(),
            7,
            launch_pack,
            launch_pack_error,
        );
        app.save_path = path.clone();

        assert!(!app.save_session(), "nothing seeded, nothing to save");
        assert!(
            notice_text(&app).contains("nothing to save"),
            "{}",
            notice_text(&app)
        );
        assert!(!path.exists(), "a refused save writes nothing");

        app.step().expect("seed and first tick");
        let saved_tick = app.world.as_ref().expect("seeded").tick();
        let saved_checkpoint = app.runner.as_ref().expect("seeded").checkpoint();
        assert!(app.save_session(), "a seeded match saves");
        assert!(path.exists());
        assert!(!tmp.exists(), "the write leaves no tmp behind");
        let decoded = SavedSession::decode(&std::fs::read(&path).expect("the save reads"))
            .expect("the save decodes");
        assert_eq!(decoded.tick, saved_tick);
        let saved_hash = app.world.as_ref().expect("seeded").state_hash();

        for _ in 0..10 {
            app.step().expect("step");
        }
        let first_id = app
            .world
            .as_ref()
            .expect("seeded")
            .entities()
            .first()
            .expect("an entity")
            .id
            .0;
        app.selection.ids.push(first_id);

        assert!(app.load_session(), "the saved match loads");
        let world = app.world.as_ref().expect("loaded");
        assert_eq!(world.tick(), saved_tick);
        assert_eq!(world.state_hash(), saved_hash);
        assert!(app.paused);
        assert_eq!(app.ticks, saved_tick);
        // **Load-bearing** (the script suite's steps pin is the same claim at the
        // seam): the restored runner resumes the saved schedule. A load that
        // skipped `restore_checkpoint` would bring the world back identical -
        // hash and all - under a fresh runner that re-fires every step from
        // the top, and nothing else in this test would notice.
        assert_eq!(
            app.runner.as_ref().expect("restored").checkpoint(),
            saved_checkpoint,
            "the loaded runner resumes the saved schedule, not a fresh one"
        );
        assert!(
            app.selection.ids.is_empty(),
            "load clears the old match's selection"
        );

        // Bare world bytes are headless-only: refused, and the match is untouched.
        let pack = ruage_data::ContentPack::load(&config_dir).expect("the pack");
        let bare = app
            .world
            .as_ref()
            .expect("loaded")
            .state(&pack)
            .expect("the world writes itself down");
        std::fs::write(&path, &bare).expect("write the bare file");
        app.selection.ids.push(first_id);
        app.menu_open = true;
        assert!(!app.load_session());
        assert!(notice_text(&app).contains("bare"), "{}", notice_text(&app));
        let world = app.world.as_ref().expect("still loaded");
        assert_eq!(world.tick(), saved_tick);
        assert_eq!(world.state_hash(), saved_hash);
        assert_eq!(
            app.selection.ids,
            vec![first_id],
            "a refused load keeps the selection"
        );
        assert!(app.menu_open, "a refused load leaves the menu as it was");

        // A truncated envelope is corrupt, not bare - and equally untouched.
        assert!(app.save_session(), "re-save a good envelope");
        let mut bytes = std::fs::read(&path).expect("the envelope reads");
        bytes.truncate(bytes.len() / 2);
        std::fs::write(&path, &bytes).expect("write the cut envelope");
        assert!(!app.load_session());
        assert!(
            notice_text(&app).contains("corrupt"),
            "{}",
            notice_text(&app)
        );
        assert!(
            notice_text(&app).contains(&slot_display),
            "a decode refusal names the file it refused: {}",
            notice_text(&app)
        );
        let world = app.world.as_ref().expect("still loaded");
        assert_eq!(world.tick(), saved_tick);
        assert_eq!(world.state_hash(), saved_hash);
        assert_eq!(app.selection.ids, vec![first_id]);
        assert!(app.menu_open);

        // No file at all.
        std::fs::remove_file(&path).expect("remove the save");
        assert!(!app.load_session());
        assert!(
            notice_text(&app).contains("no save found"),
            "{}",
            notice_text(&app)
        );
        assert!(
            notice_text(&app).contains(&slot_display),
            "a missing-save refusal names the path it looked for: {}",
            notice_text(&app)
        );
        // `_cleanup` drops here, sweeping the slot either way.
    }
}
