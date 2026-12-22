# @claas.dev/workflows

## 0.2.0

### Minor Changes

- 16eb468: `check-rust.yml` runs `claas lint --format github`, so each finding shows on the pull request's changes.
- b4b401e: `check-rust.yml` runs `claas lint`: the tool now takes a subcommand for each check, starting with `lint`.
- 354c8f0: The Rust tool `claas-dev-lint` is now `claas`. `check-rust.yml` takes `claas-revision` instead of `claas-dev-lint-revision`, and runs `claas`. A project's exceptions change with it: the condition and lint namespace are `claas` (`#[cfg_attr(claas, expect(claas::conversion, reason = "…"))]`, and `check-cfg = ["cfg(claas)"]`), and the reasons move to `[workspace.metadata.claas]`.

## 0.1.0

### Minor Changes

- 7505bb4: The shared workflows get versions of their own, tagged with the bare version, such as `0.1.0`, so a project pins a commit with its version in the comment.
