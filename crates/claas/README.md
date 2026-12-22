# claas

Checks a repository's Rust for rules of the Rust guideline that Clippy has no lint for, and its Cargo lints against the shared ones. It reads every `.rs` file and `Cargo.toml` in the folder it's given, apart from `target/`, `.git/` and `node_modules/`, shows each finding with its rule and its code, the way rustc and Cargo show theirs, and fails when there is one.

It started in [week-budget-planner](https://github.com/SantaClaas/week-budget-planner), whose [Rust guideline](https://github.com/SantaClaas/week-budget-planner/blob/main/docs/guidelines/rust.md) the rules come from until the guidelines move here.

## Running it

In this repository:

```sh
cargo run --locked --package claas -- lint .
```

In another project, installed from this repository at a fixed commit, which Cargo builds with this repository's `Cargo.lock`. It needs Rust 1.100 or newer: run it inside a project that pins that toolchain, or name it (`cargo +1.100.0 install …`).

```sh
cargo install --locked --git https://github.com/SantaClaas/claas.dev --rev <commit> claas
claas lint .
```

`--format github` prints each finding as a GitHub workflow command instead, on standard output, so a GitHub Actions run shows it on the pull request's changes. The shared `check-rust.yml` runs it that way. On a terminal the findings are in color, unless `NO_COLOR` is set.

## As a library

The same crate is a library, for a program that runs the checks itself. Each check is a pure function over the files it needs, and one beside it reads them from a folder:

```rust
use std::path::Path;

// Reads the repository's files from the folder, then checks them.
let findings = claas::lint::check(Path::new("."))?;

// Or reads them first, to keep the text, such as for showing the code a finding points at.
let files = claas::lint::read_files(Path::new("."))?;
let findings = claas::lint::check_files(&files);

// Or checks files from anywhere, by their path inside the repository, with their text.
let path = claas::lint::RelativePath::try_from("src/main.rs")?;
let files = claas::lint::Files::from([(path, "fn main() {}\n".to_owned())]);
let findings = claas::lint::check_files(&files);
```

A finding has its place, its message, and for Rust code the rule that found it. The place is the whole repository (for a settings file it's missing), a file, or code in a file with its line, column and the byte range of the code. A path is a `RelativePath`, which can only be a path inside the repository, and a rule is a `Rule`, with the name an expectation gives it. A finding prints as one line, `file:line:column: message`, the way compilers and editors write a place. Without the default `cli` feature the crate leaves out the command line and clap:

```toml
claas = { version = "…", default-features = false }
```

## The rules

Each rule has a name, which every finding shows. The first two are on Rust code, and an expectation in the code can name them (see Exceptions below); the third reports problems with those expectations; the others compare a project's settings files with the shared ones, and their exceptions are reasons in Cargo's metadata or comments in the file.

- **A conversion is a `TryFrom` or a `FromStr`**, `claas::conversion` ([`src/lint/conversion.rs`](src/lint/conversion.rs)), as [Values with rules](https://github.com/SantaClaas/week-budget-planner/blob/main/docs/guidelines/rust.md#values-with-rules) asks. It fails on a function in a type's own `impl` that takes no `self`, takes one value, and returns the type in an `Option` or a `Result`, such as `fn read(number: i64) -> Option<Self>`. Clippy's `should_implement_trait` only knows the trait methods' own names, such as `from_str`, so it misses one called `read` or `parse`. Where such a function can't be the trait's, say a `const fn` that a constant calls, an expectation on it says why (see Exceptions below).

- **A trait object only where it's needed**, `claas::dyn_trait` ([`src/lint/dyn_trait.rs`](src/lint/dyn_trait.rs)), as [Types and dispatch](https://github.com/SantaClaas/claas.dev/blob/main/packages/guidelines/guidelines/rust.md#types-and-dispatch) asks. It reports every `dyn`, since no tool can tell whether a generic, `impl Trait` or an enum would do. One that's needed says why with an expectation, such as one a library's API requires. Clippy's `disallowed-types` can't do it: it bans a trait everywhere, in bounds too.

- **Expectations that hold**, `claas::expectation` ([`src/lint/expectation.rs`](src/lint/expectation.rs)), like rustc's report of an unfulfilled `#[expect]`. It fails on an expectation that names a rule that isn't on Rust code, gives no reason, or covers no finding any more, and on any other attribute behind the `claas` condition, such as `cfg_attr(claas, allow(…))` or `cfg_attr(all(claas, test), …)`, which would otherwise cover nothing without a word. It can't be expected itself.

- **The shared lint levels**, `claas::lint_levels` ([`src/lint/lint_level.rs`](src/lint/lint_level.rs)). Cargo can't take a workspace's lints from another repository, so every project keeps them in its own `Cargo.toml`, and this rule compares them with [`shared-lints.toml`](shared-lints.toml), which is built into the tool. It fails when the repository's `[workspace.lints]` (or a single crate's `[lints]`) leaves out a shared lint or sets it weaker, unless the project says why in its metadata, which Cargo leaves to tools (`[package.metadata…]` for a single crate), and fails on a reason for a lint that isn't weaker any more:

  ```toml
  [workspace.metadata.claas.weaker-lints.rust]
  unsafe_code = { reason = "The browser crate needs it for its bindings." }
  ```

  It also fails when a crate in a workspace doesn't take the workspace's lints (`lints.workspace = true`). A project may add lints and make any of them stricter. This repository's own `Cargo.toml` holds the same levels, and its CI runs the tool on it, so the two can't drift apart.

- **The shared cargo-deny settings**, `claas::deny_settings` ([`src/lint/deny.rs`](src/lint/deny.rs)). cargo-deny reads one file, so every project keeps its own `deny.toml`, and this rule compares it with [`shared-deny.toml`](shared-deny.toml). It fails when a shared setting is left out or weaker, or a list such as `licenses.allow` has an entry the shared list doesn't, unless the project says why in its Cargo metadata, laid out like the file, and on a reason nothing needs any more:

  ```toml
  [workspace.metadata.claas.weaker-deny.licenses.allow]
  "MPL-2.0" = { reason = "webpki-roots is MPL-2.0; read on 2026-12-20." }
  ```

  An ignored advisory needs cargo-deny's own reason, `{ id = "RUSTSEC-…", reason = "…" }`. A repository with a `Cargo.toml` at its top has to have a `deny.toml`.

- **A reason for each typos exception**, `claas::typos_reasons` ([`src/lint/typos.rs`](src/lint/typos.rs)). Each project's exceptions are its own, so only the rule is shared: every file left out and every word allowed in `typos.toml` (or `_typos.toml`, `.typos.toml`) has a comment saying why, above it or at the end of its line. One comment above a group of entries, with no blank line between them, covers the group.

## Exceptions

An exception to a rule on Rust code is written like rustc's `#[expect]`, inside a `cfg_attr` whose condition nothing sets:

```rust
#[cfg_attr(claas, expect(claas::conversion, reason = "A constant calls it."))]
const fn read(number: i64) -> Option<Self> { … }
```

Stable Rust can't name another tool's lint in `#[expect]` yet (`#![register_tool]` is unstable, [rust-lang/rust#66079](https://github.com/rust-lang/rust/issues/66079)), so rustc drops the attribute before it resolves it, and this tool reads it. It costs nothing in the build and needs no dependency; the shared lints' `check-cfg` tells rustc the condition. It covers the item it's on with everything inside, needs a reason, and fails when the rule finds nothing there any more, as rustc's does. Once a crate can register a tool's name on stable Rust, the `cfg_attr` around it goes and the `expect` stays; a test (`register_tool_is_still_unstable`) fails on the first pinned toolchain where that compiles, as the reminder.

A new rule is a module of its own with a `check` that takes a file's text, called from [`src/lint.rs`](src/lint.rs). A new check that isn't a lint rule is a subcommand of its own, in [`src/main.rs`](src/main.rs).

## License

Apache 2.0, in [`LICENSE`](../../LICENSE) at the root of the repository.
