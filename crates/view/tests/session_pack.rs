//! Pack drift at the save slot: a session may be written or read only under
//! the pack the window launched with. The window seeds its world from tables
//! it loaded file-by-file at launch, so a pack edited since launch - or one
//! carrying overrides the window never loaded - makes a save that would not
//! read back as this match. `session_pack_refusal` is that decision, pure, so
//! it can be pinned without a window.

use std::path::PathBuf;

use ruage_data::ContentPack;
use ruage_view::session_pack_refusal;

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn pack() -> Option<ContentPack> {
    let units = repo("config/gamedata/units.toml");
    if !units.exists() {
        eprintln!(
            "skipping: {} is not present (generated data, D8)",
            units.display()
        );
        return None;
    }
    Some(ContentPack::load(&repo("config")).expect("the pack"))
}

/// The repo pack as fixture, overrides cleared so the identical-pack case is
/// about identity, not about what `config/overrides.toml` happens to hold.
fn clean(pack: &ContentPack) -> ContentPack {
    let mut pack = pack.clone();
    pack.override_log.clear();
    pack
}

#[test]
fn identical_packs_may_save_and_load() {
    let Some(pack) = pack() else { return };
    let (fresh, launch) = (clean(&pack), clean(&pack));

    assert_eq!(session_pack_refusal(&fresh, Some(&launch), None), None);
}

#[test]
fn a_pack_changed_since_launch_is_refused_by_part_name() {
    let Some(pack) = pack() else { return };
    let launch = clean(&pack);
    let mut fresh = clean(&pack);
    // One part's hash changed, and the pack identity with it - the edit
    // between launch and save, in miniature.
    fresh.parts.insert("sim.toml".to_owned(), 0);
    fresh.hash ^= 1;

    let refusal =
        session_pack_refusal(&fresh, Some(&launch), None).expect("a changed pack must refuse");

    assert!(
        refusal.contains("changed since launch"),
        "the refusal names the drift: {refusal}"
    );
    assert!(
        refusal.contains("sim.toml"),
        "the refusal names the differing part: {refusal}"
    );
}

#[test]
fn pack_overrides_in_force_are_refused_by_name() {
    let Some(pack) = pack() else { return };
    let launch = clean(&pack);
    let mut fresh = clean(&pack);
    fresh.override_log = vec!["unit 83 speed replaced".to_owned()];

    let refusal = session_pack_refusal(&fresh, Some(&launch), None)
        .expect("overrides the window did not load must refuse");

    assert!(
        refusal.contains("overrides"),
        "the refusal names the overrides: {refusal}"
    );
    assert!(
        refusal.contains("unit 83 speed replaced"),
        "the refusal names the override itself: {refusal}"
    );
}

#[test]
fn no_launch_pack_captured_at_all_refuses() {
    let Some(pack) = pack() else { return };

    let refusal =
        session_pack_refusal(&pack, None, None).expect("no launch pack captured must refuse");

    assert!(
        refusal.contains("launch"),
        "the refusal names the missing launch pack: {refusal}"
    );
}

#[test]
fn a_launch_pack_error_is_refused_by_name() {
    let Some(pack) = pack() else { return };

    let refusal = session_pack_refusal(&pack, None, Some("units.toml is part of the content pack"))
        .expect("an unknown launch pack must refuse");

    assert!(
        refusal.contains("units.toml is part of the content pack"),
        "the refusal names the launch failure: {refusal}"
    );
}
