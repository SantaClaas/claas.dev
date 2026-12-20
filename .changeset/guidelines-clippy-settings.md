---
"@claas.dev/guidelines": minor
---

Shares `clippy.toml` too: `sync` writes it from the shared settings and the project's own in `clippy.in-this-project.toml`, and a project setting that replaces a shared one needs a reason under `files` in `guidelines.json`.
