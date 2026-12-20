# 0007 The tools in Rust

**Status:** Accepted, 2026-12-20.

## Context

The author prefers Rust wherever it can do the job, for its type system and its strictness, and wants the tools and infrastructure in it. JavaScript stays the better tool for apps that are mostly frontend, so the apps aren't part of this, for now (the author, 2026-12-19).

The tools that come from week-budget-planner (see [0004](0004-npm-packages.md)) need different things:

- **Files and processes only:** the checks for links, the glossary, dependencies and crate age, `sync`, the module graph, the iconset build (which uses svgo today) and most of the metrics.
- **TypeScript's types:** the must-use check and the TypeScript metrics read types through the TypeScript compiler's own API (`typescript/sync`, stable since TypeScript 7.1).
- **oxlint's plugin API:** the lint rules. oxlint takes rules from outside as JavaScript plugins (`jsPlugins`).

[tsrs](https://runtimewire.com/article/cloudflare-tsrs-rust-typescript-compiler-wasm), a Rust port of the TypeScript compiler that Cloudflare and VoidZero announced on 2026-10-20 and are developing inside Oxc, may one day give Rust code TypeScript's types. It is experimental.

The author is starting to write lint rules for Rust code too (the author, 2026-12-19). The first one was written in week-budget-planner on 2026-12-19, as a command-line tool of its own (`crates/lint`) that parses the Rust with rust-analyzer's parser (`ra_ap_syntax`): a type's own function that turns one value into the type and can fail has to be a `TryFrom` or `FromStr`. Clippy has no lint for it, and the rule only needs the syntax tree, not types.

## Decision

- **One command-line tool, written in Rust**, holds the checks for links, the glossary, dependencies and crate age, `sync`, the module graph, the iconset build and the metrics that need no types. `sync` starts in TypeScript, in `@claas.dev/guidelines`, until this tool ships through npm (see [0006](0006-guidelines-for-agents.md)).
- **What needs TypeScript's types stays TypeScript for now**: the must-use check and the TypeScript metrics. They move to Rust once tsrs, or another Rust crate, gives Rust code TypeScript's types and is stable enough to depend on.
- **The oxlint rules stay TypeScript** as long as oxlint only takes rules from outside as JavaScript plugins.
- **Runtime code isn't tooling and stays TypeScript**, such as the typed broadcast channel (the author, 2026-12-19). So does the website (see [0003](0003-astro.md)).
- **The tool is called `claas`** (the author, 2026-12-20), in [`crates/claas/`](../../crates/claas/): one tool, with a subcommand for each check, which the other checks join as they move to Rust. It's on crates.io under that name. Its command line is parsed with [clap](https://crates.io/crates/clap) (the author, 2026-12-20). The same crate is a library, so another program can run the checks itself (the author, 2026-12-20): each check is a pure function over the files it needs, and the command, which reads them and prints the findings, is the edge around it. clap is behind the default `cli` feature, so a program that only uses the library doesn't build it.
- **The Rust lint rules live here too, in `claas`**, the tool week-budget-planner's first rule started as (the author, 2026-12-20). It parses the Rust with rust-analyzer's parser and runs on its own, after Clippy. A project installs it with `cargo install --git` at a fixed commit until it's published.
- **The shared Rust settings are checked by the tool, since Cargo can't share them.** A workspace takes its lints only from its own `Cargo.toml`, and `clippy.toml`, `rust-toolchain.toml` and `.cargo/config.toml` can't include another file. So `claas` carries the shared Clippy and Rust lint levels and fails when a project's `[workspace.lints]` misses one or sets it weaker. A project may add lints or make one stricter, and setting a shared one weaker needs a reason in `[workspace.metadata.claas]`, as a lint exception says why in TypeScript. Cargo leaves its metadata tables to tools, as the release-age exceptions already use them, so the reason is data the tool reads and checks, and a reason for a lint that is no longer weaker fails too. The author asked for it to be built, and for `clippy.toml`, `deny.toml` and the typos settings to be shared too (the author, 2026-12-20). `claas` checks the lint levels against [`crates/claas/shared-lints.toml`](../../crates/claas/shared-lints.toml).
- **Each settings file is shared the way its contents allow.** None of the three tools can include another file:
  - **`clippy.toml` is copied** by `sync`, since its settings are the same everywhere and flat. A project's own go in `clippy.in-this-project.toml`, which `sync` appends; one that replaces a shared setting needs a reason in `guidelines.json`, and `sync` leaves the shared one out.
  - **`deny.toml` is checked** by `claas` against [`crates/claas/shared-deny.toml`](../../crates/claas/shared-deny.toml), since each project has its own licenses and ignored advisories, and TOML can't open a table twice, so appending doesn't work. A weaker setting, or a license the shared list doesn't have, needs a reason in `[workspace.metadata.claas.weaker-deny]`, and an ignored advisory needs cargo-deny's own `reason`.
  - **The typos settings share only a rule:** their exceptions are each project's own, so `claas` checks that each has a comment saying why. A comment is the reason here, not a sign of a deviation, since the entry is the exception.
- **A reason for a deviation is data, not a comment** (the author, 2026-12-20): Cargo's metadata for the Cargo settings, and `guidelines.json` for `sync`. A tool reads it, can require it to say something, and fails when it's no longer needed.
- **An exception to a rule on Rust code is an `expect` attribute** (the author, 2026-12-20): `#[cfg_attr(claas, expect(claas::conversion, reason = "…"))]`, like rustc's own, which the tool reads from the syntax tree. Stable Rust can't name another tool's lint in `#[expect]`, since `#![register_tool]` is unstable ([rust-lang/rust#66079](https://github.com/rust-lang/rust/issues/66079)), so the `cfg_attr`, whose condition nothing sets, drops it before rustc resolves it; the shared lints' `check-cfg` tells rustc the condition. It needs a reason and fails when nothing fulfils it, as rustc's does, and every rule on Rust code shares it.

## Alternatives

- **For exceptions in Rust code, a comment** (`// Not a conversion: <why>`): free text each rule had to find in its own way, and nothing noticed when it was no longer needed.
- **An attribute macro crate** (`#[claas::expect(…)]`), which returns the item unchanged: it reads best and could refuse a mistyped rule at compile time, but every crate would depend on it, it would have to be on crates.io since the shared `deny.toml` refuses git dependencies, and it only marks items. The text inside is the same, so moving to it later is a search and replace.
- **Doc comments**, such as a section the way Clippy checks `# Errors`: they're published documentation, for the API's users, not for the lint.

- **[Dylint](https://github.com/trailofbits/dylint) for the Rust lint rules**, since Clippy takes no rules from outside. Dylint's rules run inside the compiler, with types, but have to be built against one nightly toolchain each. The first rule needs only the syntax tree, which a tool of its own reads on the stable toolchain the projects already pin. Dylint is still the way for a rule that needs types.
- **Keep the tools in TypeScript**, as in week-budget-planner. Lost to Rust's type system and strictness (the author, 2026-12-19).
- **Pass the shared lint levels on the command line from a shared workflow**, as in `cargo clippy -- --deny clippy::pedantic`. Nothing to keep in each project, but only CI would apply them: the editor and a local `cargo clippy` wouldn't, so problems would show up late.
- **Include a shared `.cargo/config.toml`** through Cargo's config `include`. As far as known, it is still unstable and only on nightly, and the toolchain is pinned to stable.
- **Move everything to Rust now**, the must-use check included. Not possible yet without a Rust crate that knows TypeScript's types.

## Consequences

- **The tool is published as a plain executable per platform**, the way TypeScript's native compiler is (the author, 2026-12-20): `@claas.dev/cli`, whose small launcher runs the executable from the one of `@claas.dev/cli-<platform>` that npm installed, picked through `optionalDependencies` by each package's `os` and `cpu`. That needs no install scripts, which strict pnpm settings refuse unless listed. oxlint ships Node add-ons instead, since its JavaScript plugins run in its own process, which this tool doesn't need. A release builds the tool for every platform.
- **Projects without Node**, such as a crate on its own, can use the tool too, through `cargo install` or a binary attached to the release.
- **This repository has two toolchains**, two kinds of tests and two supply chains, kept as in week-budget-planner's `deny.toml`, crate-age check and Rust guidelines. Cargo waits a week before it resolves a new version (`.cargo/config.toml`), but nothing here checks the ages in `Cargo.lock` yet, as week-budget-planner's crate-age check does; that check is one of the tools to move here.
- **The iconset build needs a Rust SVG optimizer** in svgo's place.

## Still open

- Whether the must-use check and the TypeScript metrics ship as a package of their own until they move, or inside the oxlint plugin's package.

## Revisit

- **When `#![register_tool]` is stable** ([rust-lang/rust#66079](https://github.com/rust-lang/rust/issues/66079)), the expectations drop their `cfg_attr` and become plain `#[expect(claas::…)]` with the tool registered (the author asked to switch as soon as it is, 2026-12-20). The test `register_tool_is_still_unstable` in `crates/claas/src/lint/expectation.rs` fails on the first pinned toolchain where it compiles; subscribing to the tracking issue on GitHub gives earlier notice.
