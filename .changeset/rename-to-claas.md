---
"@claas.dev/workflows": minor
"@claas.dev/guidelines": minor
---

The Rust tool `claas-dev-lint` is now `claas`. `check-rust.yml` takes `claas-revision` instead of `claas-dev-lint-revision`, and runs `claas`. A project's exceptions change with it: the condition and lint namespace are `claas` (`#[cfg_attr(claas, expect(claas::conversion, reason = "…"))]`, and `check-cfg = ["cfg(claas)"]`), and the reasons move to `[workspace.metadata.claas]`.
