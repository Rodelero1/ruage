# ADR 0028: delete on sign-off (signed 2026-12-11)

A reviewed decision lives in its ADR. Once the ADR signs, the bank row is deleted.

- **D-id alias:** D240 (2026-11-16).
- **Status:** Signed 2026-12-11. Deleted 1 bank row on sign-off: D240.

## Context

The bank holds every ruling in one frozen file, and no session can load it. The migration order moves each live rule into a signed design record, one slice at a time, with the manifest keeping the mapping so every deletion stays traceable. The never-delete rule was written after the corpus fell from 187 decisions to one while the check stayed green: a dead rule kept its id and its body and gained a pointer, so no session could silently lose evidence. That protection stays for everything not yet migrated. What changes is the end state of a migrated row: keeping it after its rule has a signed home teaches each new session two sources of truth, and the conflict table already granted a one-time break for the migration on the understanding that the old rule would resume afterwards. The owner has now ruled the break permanent instead: migration ends in deletion.

## Decision

Once a bank row is reviewed and its live rule rests in a signed design record, the row is deleted from the frozen bank, from the areas table, and from the generated live files, in the signing commit. The manifest maps the deleted id to its record, and that mapping is the trace. The shrink check excuses exactly the ids the manifest records as signed and refuses every other loss. When the bank is empty, the id mentions are swept from the manifest, the checklists and the tooling, and the manifest itself is retired; what remains is design records, live files and review notes, none of which name an id.

## Considered options

Keep every row forever with a pointer at its head: the bank stays an 8,000-line file no session can load, and each migrated rule is read twice under two ids; rejected - the manifest already carries the trace, and the trace is what the pointer was for.

Delete rows without migrating them: the evidence a future session needs to disagree with the replacement goes with the row; rejected - review-then-migrate is the condition, and the sign-off checklist pins it.

## Consequences

The never-delete rule is superseded: it still describes everything not yet migrated, and it no longer blocks a signed migration. The conflict table's one-time break is closed, superseded by this standing rule. The tool change is small and pinned: the shrink check takes the signed set and excuses only it. Already-signed deletions whose rows left before their mapping existed stay as they are; the manifest covers them from here.

## Sign-off checklist

- [x] RED tool pin watched failing (signed-row deletion refused without the exemption)
- [x] GREEN tool pin (exemption for manifest-signed ids, unsigned loss still refused)
- [x] Full tools suite: new pin green, one pre-existing Areas failure named (fails on clean HEAD)
- [x] `python3 tools/decision_index.py` regen, live regen
- [x] Review note with Performance + Stability
- [x] Owner verdict: sign 2026-12-11 (delete-on-signoff, D240 first)
- [x] On sign: D240 bank row deleted, MANIFEST maps D240 to 0028

## Status 2026-12-11, signed (D240 deleted)

The never-delete rule was the first migration under its own replacement: its live meaning is this record, its bank row is gone, and the shrink check no longer reports it as loss.
