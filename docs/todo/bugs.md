# PHPantom — Bug Fixes

Every bug below must be fixed at its root cause. "Detect the
symptom and suppress the diagnostic" is not an acceptable fix.
If the type resolution pipeline produces wrong data, fix the
pipeline so it produces correct data. Downstream consumers
(diagnostics, hover, completion, definition) should never need
to second-guess upstream output.

Each entry below carries an **Impact · Complexity** rating using the same
scale defined in [`docs/todo.md`](../todo.md), but a bug's row lives
**here only** — do not add or link a bug entry to `docs/todo.md`'s sprint
or backlog tables. This file is its own list, not a domain document
sprint items draw from: whenever it holds anything, that is actively
addressed, independently of sprint planning.

Bugs land here from wherever they surface: found while working on another
task, or sweeps of the sample projects under `projects/`. Entries are
grouped by the mechanism that has to change, not by the symptom that
surfaced: one entry is one root cause, however many shapes it shows up in.

## Crashes

No outstanding items.

## Type comparison

No outstanding items.

## Conditional return types

No outstanding items.

## Standard-library return types

No outstanding items.

## Narrowing

No outstanding items.

## Array types

No outstanding items.

## Enums

No outstanding items.

## Laravel

No outstanding items.

## Blade

No outstanding items.

## Templates

No outstanding items.

## Framework names in strings

No outstanding items.

## Name resolution

No outstanding items.

## Code actions

No outstanding items.

## Workspace indexing

### B1176. A class resolved while its file changes can keep its old members

**Impact: Low · Complexity: Medium**

Resolving a class merges the members of its parents and traits, and stores
the result in `resolved_class_cache` when it is done. If one of those
classes changes in between, by an edit or on disk, the eviction
(`evict_fqn()` or `clear()`) runs before the insert. The entry built from
the old members is then stored and served until something evicts it again.

Found by reading the code, not seen happening. The inserts are in
`src/virtual_members/resolve.rs`, and `insert_linked_class()` has the same
gap. Refusing an insert when the cache was invalidated since the resolution
started covers a changed parent or trait, but not the class itself: the
caller loaded it before the resolution started.

## Miscellaneous

No outstanding items.
