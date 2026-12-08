# Review: single-walk RED (ADR 0026 draft, work-walk pin)

No production lines. ADR draft + compact + one pin test.

## Performance

Measured, this tree:

* `work_walk` (new pin, gather past a stander placed after the route exists, 1500 ticks): 0.83 s.
* `evasion` (plain-walk pins, rerun after the fixture reshape): 8 passed, 2.33 s.
* `cargo fmt --check`: clean.

Full suite + clippy + gate owed before the unification lands (this slice stages the RED/pin, not the exemption removal).

## Stability

Attacked:

* Plan-time avoidance defeated on purpose: the stander spawns after the gather order lands, squarely on the straight lane, so going round can only come from the step + replan, never from the first plan.
* Strict box asserted (`dx.abs() < reach && dy.abs() < reach`), touching the grown face allowed as the certified graze - the same ruler as the plain-walk pin.
* First cut of the fixture stayed green for the wrong reason (stander present before the order, planner routed round); reshaped to spawn-after-order and re-watched. The open-lane gather shape holds with no help from the exemptions - the live walk-through lives in crowd/no-room + mates + seats, which the unification slice hunts next.
* No blind `??` staging: foreign untracked files in the tree (scenario captures, `.ssh/`, images) left alone; only the ADR, the compact, this note, and the pin test staged by name.
