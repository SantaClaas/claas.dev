# @claas.dev/guidelines

## 0.2.0

### Minor Changes

- 354c8f0: The Rust tool `claas-dev-lint` is now `claas`. `check-rust.yml` takes `claas-revision` instead of `claas-dev-lint-revision`, and runs `claas`. A project's exceptions change with it: the condition and lint namespace are `claas` (`#[cfg_attr(claas, expect(claas::conversion, reason = "…"))]`, and `check-cfg = ["cfg(claas)"]`), and the reasons move to `[workspace.metadata.claas]`.

### Patch Changes

- 6c2baf1: The Rust guideline names `let_underscore_must_use`, which the shared lints now turn on: an error thrown away with `let _ =` needs an exception with a reason, like one dropped with `.ok()`.

## 0.1.0

### Minor Changes

- 683ba48: Shares `clippy.toml` too: `sync` writes it from the shared settings and the project's own in `clippy.in-this-project.toml`, and a project setting that replaces a shared one needs a reason under `files` in `guidelines.json`.
- 9dcf69e: The first release: the shared principles, Rust and GitHub Actions guidelines, and `claas-dev-guidelines sync`, which copies the topics a project's `guidelines.json` names into `docs/guidelines/`, `.claude/rules/` and `.agents/rules/`, with the project's own additions appended. `sync --check` fails when a copy is missing, out of date or was edited by hand.

### Patch Changes

- d625b19: The Rust guideline says how to write a crate's name: hyphens for a command, underscores for a library.
- f857b35: The Rust guideline says that `claas-dev-lint` reports every `dyn`, and how a trait object that earns its keep says why.
