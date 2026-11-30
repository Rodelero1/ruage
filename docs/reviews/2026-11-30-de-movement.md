# Task 6 review — movement alignment: pause, margins, ignore, contact

*2026-11-30. Implementer: Task 6 slice of the DE-pathfinding plan. Position:
movement-alignment slice after the routing engine settled (Task 5) — pause
values, margin policy, ignore shape, contact operator, each per the
owner-picked winner. There is no owner pick on record for any of the four
rows, so nothing flips: each live value is pinned with a test, both sides
recorded, and four U-rows filed (U33–U36). No production line changes.*

## Verdicts (one per row)

1. **Pause durations — PINNED (U33).** Live `PAUSE_MIN_MS = 250`,
   `PAUSE_SPREAD_MS = 1251` (`lib.rs:69-72`) is the binary's own
   `rand()*1.25/32767 + 0.25` (D205, `motion.rs:185`), already pinned over
   the pack by `head_on.rs`' `the_loser_stands_for_the_drawn_pause`. DE side
   is genie-only: `ally_pause = 0.1` / `other_pause = 0.5`
   (`movement/walk.rs:89-92`, `builds/158041.ncl:190,201`) — verdict NOT
   CLOSEABLE, and no DE exe pause read exists in the Task 1 table. New pin
   `pause_releases_per_de` (pack-free corridor, wide-bodies): first stand
   **19 ticks = 0.95 s**, inside the live 5–30 band, outside DE's 2–10.
2. **Growth margin — PINNED at exactly 1.0 (U34).** No multiplier exists
   anywhere in `geometry.rs`: every grown box is exactly `half + reach`.
   DE scales ×0.95 at one site only (ActionGather `0x140b7b441`) and 1.0 at
   the walk/MovingObject sites (Task 1 §§1–2); the menu x0.5 / x4.0+0.1 and
   genie's 0.5/0.6/0.4 tunings sit outside the ported surface. New pin
   `growth_has_no_095_shrink`: a straight ray grazing a grown box at 0.97×
   its depth bends (waypoints off-column), and the bent walk certifies clean
   against the exact-grown box — a 0.95 shrink would walk it straight.
3. **Ignore list — id-array half ALREADY CONFORMANT, pinned; bitmask half
   filed (U35).** Live is an id-set throughout: mover skipped by id at plan
   time (D331), moving bodies dropped by motion, moving mates skipped by id
   at step time (`motion.rs:725`, `mates: BTreeSet<EntityId>`). That matches
   both id-array sites genie confirms as genuine DE (`smoothing_ignore` six
   slots, `query_ignore` mover + target). DE's bitmask-row setter
   (`0x141075b80`) is mechanism-CLOSED with meanings UNREAD — needs a DE
   read (register row 31 owns the mate-list plan port). New pin
   `same_tick_villagers_are_not_mates`: `is_mate` is false for same-tick
   villagers while the higher id still pauses on the meeting and both arrive.
4. **Contact operator — PINNED strict `<` (U36).** Live collides only on
   strict overlap (`body_touches`, body-loop `>=` skip, strict-interior
   entry cut). HD collides on touch (four `<=`, re-verified Task 1 §5) plus
   the `+0x268` inset (register row 30, P3-blocked); DE's overlap goes
   float→tile→bitmask with touching-tile inclusion UNREAD. New pin
   `contact_wedge_operator` plus a true A/B below.

## The wedge A/B (contact row, measured)

Corridor unit-target walk at a stander exactly `reach + one step` away, so
the march onto the grown face is exact. Live (`<`) trace to Idle:

- 10th step `(130796, 222040)` — 4 raw short of the face in x, still walking;
- 11th step `(131560, 222000)` — the exact-touch lane point (dy = 8000
  exactly) is taken, still `Move`;
- arrival tick **40** at the goal tile `(150000, 230000)`.

Temporary local edit (restored, `git diff` clean after): `body_touches`
`<` → `<=`. Same fixture then arrives at tick **10** on `(130796, 222040)`
— the exact-touch landing ends the walk **30 ticks early**, 19,204 raw short
of the goal. That is the watched RED for the committed pin, and the size of
what a careless `<=` port would cost a lane walk. The production tree is
byte-identical before and after (edit reverted, verified by diff).

Stale-brief premises met and resolved per the controller ruling (test-plus-
record, never a no-effect edit): the brief names `box_gap_sq` as a contact
file, but `box_gap_sq` clamps at zero and holds no operator — the wedge
lives in `body_touches`/the body loop/the entry cut, which is where the pin
sits. The brief's `pause_releases_per_de` name suggests a DE-value test;
with no owner pick the honest pin is the HD band with the DE values
recorded and filed.

## Performance

- Target binary `moving_bodies`: **7 passed, 0.04 s** (was 3 passed before
  the slice; +4 pins). Stable across 3 consecutive runs (7/7, 7/7, 7/7).
- Full workspace `--no-fail-fast`: worktree **937 passed / 19 failed /
  23 ignored** vs BASE `1dd0d1f` (stash+rerun) **933 / 19 / 23** — delta is
  exactly the four new tests; all 19 failures pre-exist at BASE and panic on
  the absent generated pack (`config/gamedata/units.toml`, D8), none
  movement-related.
- Router-level A/B is vacuous and recorded as such: zero production lines
  change, so worktree-vs-BASE routes are identical by construction; the
  slice's A/B is the contact flip above, which touches production only as a
  restored probe.
- `cargo clippy --offline --all-targets -- -D warnings`: clean.
  `cargo fmt --check`: clean (after one `cargo fmt` pass).
  `tools/conformance_audit.py`: pending 0, unchanged.
  `tools/test_decisions.py`: unchanged outcome vs BASE (1 pre-existing
  dangling-D failure — verified identical at BASE before this slice's
  U-rows; the four new rows follow the U31/U32 field shape).
- `make ai-review`: attempted, no LLM backend on this box (same wall as
  Tasks 2–5); the review is this note plus the gate. Review gate
  (`tools/review_check.py`): passes.

## Stability

- **Attacked: `place_apart` displacement.** Both exact-offset fixtures
  (wedge stander at `reach + 800`, graze friend at `+7760`) assert the spawn
  stands exactly where asked — `place_apart` leaves a clear spot alone, but
  a salt/behavior change would silently move the wedge off its exact
  landing. The wedge test asserts the stander's raw position before walking.
- **Attacked: solver threading.** The wedge walk does not march straight —
  the solver threads the grown face at exact touch (`(130800, 222000)`-style
  waypoints). The pin asserts mid-walk raw positions, so a solver change
  that stops threading (or threads a different lane) fails loudly instead
  of silently un-testing the operator.
- **Attacked: the pause draw.** The pause pin asserts the band (5–30), not
  the measured 19 — a reseed changes the draw, and only a draw outside the
  band may fail. The DE band (2–10) overlaps the live band, so the pause
  row cannot discriminate DE from HD on one draw; it pins HD against
  nothing-tested, and U33 owns the discrimination (needs the DE exe read).
- **Reported, not hidden:** the margin pin's `verify_path` leg runs along
  the grown face exactly (waypoint y = face); it certifies clean only
  because touching is outside by construction — the same strictness the
  contact row pins. The two pins share one assumption and say so.
- Temp-flip hygiene: the `<=` probe was a local `sed` on `lib.rs`,
  reverted with `git checkout`, and `git status`/`git diff` confirm the
  production tree is untouched — the only modified tracked file is the test.

## Concerns

1. Brief premises keep arriving stale vs the tree (Tasks 2–6): `box_gap_sq`
   holds no operator, and "implement owner-picked values" presumes picks
   that do not exist. Re-check the tree before ordering implementation.
2. U33–U36 need owner rulings (DE exe reads named in each row) before any
   flip slice. The pause row in particular cannot be settled from genie.
3. Push left to controller (no SSH from this box).
