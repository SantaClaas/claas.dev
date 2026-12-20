# @claas.dev/guidelines

## 0.1.0

### Minor Changes

- 683ba48: Shares `clippy.toml` too: `sync` writes it from the shared settings and the project's own in `clippy.in-this-project.toml`, and a project setting that replaces a shared one needs a reason under `files` in `guidelines.json`.
- 9dcf69e: The first release: the shared principles, Rust and GitHub Actions guidelines, and `claas-dev-guidelines sync`, which copies the topics a project's `guidelines.json` names into `docs/guidelines/`, `.claude/rules/` and `.agents/rules/`, with the project's own additions appended. `sync --check` fails when a copy is missing, out of date or was edited by hand.

### Patch Changes

- d625b19: The Rust guideline says how to write a crate's name: hyphens for a command, underscores for a library.
- f857b35: The Rust guideline says that `claas-dev-lint` reports every `dyn`, and how a trait object that earns its keep says why.
