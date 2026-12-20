# 0004 Packages on npm under `@claas.dev`

**Status:** Accepted, 2026-12-20.

## Context

Projects get the shared code by installing it (see [0001](0001-one-repository.md)). Node doesn't type-strip TypeScript under `node_modules`: it stops with `ERR_UNSUPPORTED_NODE_MODULES_TYPE_STRIPPING`. So a package has to ship JavaScript.

## Decision

The packages are published to npm under the `@claas.dev` scope, which the author owns (the author, 2026-12-19), from GitHub Actions with trusted publishing and provenance, so no token is stored. A package written in TypeScript is erasable TypeScript, built to JavaScript with type declarations. The tools are written in Rust (see [0007](0007-tools-in-rust.md)).

The first packages:

| Package | What it holds | How a project uses it |
| --- | --- | --- |
| `@claas.dev/oxlint-plugin` | The lint rules, named `claas.dev/<rule>` (the author, 2026-12-19) | Through `@claas.dev/configuration`, which turns the rules on and brings the plugin |
| `@claas.dev/configuration` | The base oxlint config, tsconfig and oxfmt settings | Imported into the project's `oxlint.config.ts` and `oxfmt.config.ts`, and named in its tsconfig's `extends`, with the project's own settings on top |
| `@claas.dev/checks` | One command-line tool, written in Rust, for links, dependencies, glossary, crate age and the module graph; the must-use check stays TypeScript for now (see [0007](0007-tools-in-rust.md)). Not built yet | Scripts in `package.json`, with the paths as options |
| `@claas.dev/guidelines` | The guidelines, the agent rules, and `clippy.toml`; `deny.toml` and the typos settings are checked by `claas-dev-lint` instead (see [0007](0007-tools-in-rust.md)) | `sync`, see [0006](0006-guidelines-for-agents.md) |

Candidates once they're needed: `@claas.dev/broadcast` (the typed broadcast channel) and `@claas.dev/iconset` (the Material Symbols iconset build).

GitHub's reusable workflows live in this repository too, and projects call them pinned to a commit hash.

### Sharing the CI

The author asked for the CI to be shared (the author, 2026-12-20). week-budget-planner, ebe and this repository repeated the same steps, each copy updated by hand. They are now reusable workflows in [`.github/workflows/`](../../.github/workflows/), which this repository calls itself:

- [`check-node.yml`](../../.github/workflows/check-node.yml): pnpm and Node from `.node-version`, a frozen install, then the pnpm scripts a project names, in order.
- [`check-rust.yml`](../../.github/workflows/check-rust.yml): `cargo fmt --check`, Clippy with `--deny warnings` and any extra arguments, the tests, and `claas-dev-lint` installed at the commit a project names.
- [`check-rust-dependencies.yml`](../../.github/workflows/check-rust-dependencies.yml): cargo-deny at an exact version, built once and cached, then `cargo deny check`.
- [`check-workflows.yml`](../../.github/workflows/check-workflows.yml): actionlint and zizmor, with the project's zizmor settings.

What was found out, and how the workflows follow from it:

- **Reusable workflows, not composite actions.** Each shared piece is a whole job a project would otherwise copy, with its runner and time limit. What differs is passed in as inputs, and anything else a project needs stays a job of its own beside them, such as a build that gets deployed, which must not use a cache a pull request filled.
- **Permissions.** GitHub's docs say a called workflow's permissions "can only be maintained or reduced—not elevated". Each shared job asks for `contents: read` and nothing else, and the calling job grants that. No secrets are passed.
- **Pinning.** A project calls a workflow by commit hash with the version in a comment, as it pins every action. This repository calls its own by path (`./.github/workflows/…`), so a pull request that changes one is checked by the changed workflow. GitHub's newer self-repository syntax (`$/`) would count as pinned, but actionlint 1.7.12, the latest, refuses it, so zizmor's audit that asks for it is off until actionlint accepts it.
- **Updates.** GitHub's docs say Dependabot keeps references to reusable workflows up to date. The workflows have versions of their own (the author asked for them, 2026-12-20): a private package, `@claas.dev/workflows`, carries their version through Changesets like any package, and the release workflow tags the commit with the bare version, such as `0.1.0`, and creates its GitHub release, since there's nothing to put on npm. The tag has no `v`, which the author doesn't like and neither zizmor nor Dependabot needs (the author, 2026-12-20). A project pins the commit with `# <version>` in the comment, which zizmor checks against the tag, and Dependabot reads to propose the next one. Without them, zizmor read a package's tag on the pinned commit (`@claas.dev/guidelines@0.1.0`) as the workflows' version, and every pin needed an exception.
- **actionlint stays, pinned at 1.7.12** (the author, 2026-12-20). It checks that a workflow is correct, which zizmor doesn't: the shell in `run:` steps through shellcheck, the types of `${{ }}` expressions and which contexts each can use, the inputs passed to actions and to these shared workflows, and the workflow's structure (unknown keys, `needs:` cycles, matrices, cron). zizmor checks security only. Its first run on these workflows found an unquoted variable that would have split and globbed. 1.7.12, from March 2026, is its last release, and the fix for `$/` ([rhysd/actionlint#732](https://github.com/rhysd/actionlint/pull/732)) is open without a word from its maintainer. Unmaintained, it ages slowly: it still knows what GitHub had in March 2026, and only what GitHub added since, such as `$/`, reads as an error. It's looked at again when that fix is released, or when a second new GitHub feature trips it. The choices then:
  - **A maintained fork**, which moves trust to people not yet vetted, in every project's CI.
  - **Dropping it**, which leaves those mistakes to show up when GitHub runs the workflow, for a job that runs only on `main` or at a release possibly while publishing.
  - **A replacement of our own**, which isn't worth it: the expression types and GitHub's contexts are most of actionlint's work, and keeping them current is the maintenance it lacks. The Rust tool ([0007](0007-tools-in-rust.md)) may check rules of our own in workflows, such as a time limit on every job, without replacing it.
- **Room to adapt.** The inputs a project needs today: the scripts to run, extra Clippy arguments (a second target is a second call), the cargo-deny version, the zizmor settings and the time limit. Inputs have defaults, so a new one is an addition.

### Room to adapt

Each project has to be able to adapt the shared pieces, and what it needs will turn up over time (the author, 2026-12-19). Nothing that adds a way to adapt is built before a project needs it, but nothing is built that would make one harder to add later:

- Every package stands alone; none requires another.
- The project's own settings come last and win, where the format can extend.
- Rule options and the command-line tool take named options, so a new one is an addition.
- Versions follow semver, and projects pin them exactly.

## Alternatives

- **A Git dependency pinned to a commit**, with nothing published. It needs a build step on install, which strict supply-chain settings only allow for listed packages, and Dependabot handles it less well.
- **GitHub Packages.** It can stay private, but every install, in CI and cloud sessions too, needs a token, even to read.

## Consequences

- **Whether a project waits a week before installing a new `@claas.dev` version is its own choice** (the author, 2026-12-19). `pnpm-workspace.yaml` can't extend a shared file, so no package sets it.
- **The packages have a compile step**, unlike the scripts in week-budget-planner, which Node runs as TypeScript.
- **The broadcast channel ships inside apps**, so it would have stricter rules than the tools: no dependencies, small, a stable API.
