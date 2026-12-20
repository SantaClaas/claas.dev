---
"@claas.dev/guidelines": minor
---

The first release: the shared principles, Rust and GitHub Actions guidelines, and `claas-dev-guidelines sync`, which copies the topics a project's `guidelines.json` names into `docs/guidelines/`, `.claude/rules/` and `.agents/rules/`, with the project's own additions appended. `sync --check` fails when a copy is missing, out of date or was edited by hand.
