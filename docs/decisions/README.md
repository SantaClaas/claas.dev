# Decision records

A decision record keeps a decision that is expensive to reverse: what was decided and when, what was known then, what else was on the table and why it lost, and what follows from it. The form is Michael Nygard's [architecture decision record](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions), as in [week-budget-planner's records](https://github.com/SantaClaas/week-budget-planner/tree/main/docs/decisions).

## How a record is written

- **One file per decision**, numbered in the order they were made: `0007-short-title.md`. The number never changes, so links stay valid.
- **The sections:** Status, Context, Decision, Alternatives, Consequences.
- **Only reasons that were given.** Where a reason wasn't written down, the record says "Not recorded" instead of guessing, so the gap shows and the author can fill it. A reason filled in later names who gave it and when.
- **A record isn't rewritten.** When a decision changes, a new record replaces it, and the old one's status becomes "Replaced by" with a link. A corrected fact or a filled gap may still be edited in.
- The status is one of: Proposed, Accepted (with the date), Replaced by a later record, or Dropped.

## Records

| Record | Status |
| --- | --- |
| [0001 One repository for everything the author shares](0001-one-repository.md) | Accepted, 2026-12-20 |
| [0002 Start over, and keep only the content](0002-start-over.md) | Accepted, 2026-12-20 |
| [0003 Astro for the website](0003-astro.md) | Accepted, 2026-12-20 |
| [0004 Packages on npm under `@claas.dev`](0004-npm-packages.md) | Accepted, 2026-12-20 |
| [0005 Releases with Changesets](0005-changesets.md) | Accepted, 2026-12-20 |
| [0006 Guidelines copied into each project, skills through a plugin](0006-guidelines-for-agents.md) | Accepted, 2026-12-20 |
| [0007 The tools in Rust](0007-tools-in-rust.md) | Accepted, 2026-12-20 |
| [0008 Staged releases through trusted publishing](0008-releases.md) | Accepted, 2026-12-20 |
