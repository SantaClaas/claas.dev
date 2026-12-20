# 0004 Packages on npm under `@claas.dev`

**Status:** Proposed.

## Context

Projects get the shared code by installing it (see [0001](0001-one-repository.md)). Node doesn't type-strip TypeScript under `node_modules`: it stops with `ERR_UNSUPPORTED_NODE_MODULES_TYPE_STRIPPING`. So a package has to ship JavaScript.

## Decision

The packages are published to npm under the `@claas.dev` scope, which the author owns (the author, 2026-12-19), from GitHub Actions with trusted publishing and provenance, so no token is stored. A package written in TypeScript is erasable TypeScript, built to JavaScript with type declarations. The tools are written in Rust (see [0007](0007-tools-in-rust.md)).

The first packages:

| Package | What it holds | How a project uses it |
| --- | --- | --- |
| `@claas.dev/oxlint-plugin` | The lint rules, named `claas.dev/<rule>` (the author, 2026-12-19) | `jsPlugins` in `.oxlintrc.json` |
| `@claas.dev/configuration` | The base oxlint config, tsconfig and oxfmt settings | Imported into the project's `oxlint.config.ts` and `oxfmt.config.ts`, and named in its tsconfig's `extends`, with the project's own settings on top |
| `@claas.dev/checks` | One command-line tool, written in Rust, for links, dependencies, glossary, crate age and the module graph; the must-use check stays TypeScript for now (see [0007](0007-tools-in-rust.md)) | Scripts in `package.json`, with the paths as options |
| `@claas.dev/guidelines` | The guidelines, the agent rules, and `deny.toml`, `clippy.toml` and `typos.toml` | `sync`, see [0006](0006-guidelines-for-agents.md) |

Candidates once they're needed: `@claas.dev/broadcast` (the typed broadcast channel) and `@claas.dev/iconset` (the Material Symbols iconset build).

GitHub's reusable workflows live in this repository too, and projects call them pinned to a commit hash.

### Sharing the CI, to look into

The author wants to look into sharing the CI as well (the author, 2026-12-20); when isn't decided. week-budget-planner, ebe and this repository repeat the same steps today, each copy updated by hand:

- **Setting up the JavaScript:** pnpm and Node from `.node-version`, with the pnpm cache used only on pull requests, then a frozen install.
- **Checking the JavaScript:** lint, format check, typecheck and tests.
- **Checking the Rust:** `cargo fmt --check`, Clippy with `--deny warnings`, the tests, and `claas-dev-lint` installed at a commit of this repository.
- **Checking the Rust dependencies:** cargo-deny at an exact version, built once and cached, then `cargo deny check`.
- **Linting the workflows:** actionlint and zizmor.

What to find out before building it:

- **Reusable workflows or composite actions.** A reusable workflow is a whole job, with its runner and time limit; a composite action is steps a project's own job runs. Which fits depends on how much each project adds around the shared steps.
- **Pinning and updates.** A project would call a shared workflow by commit hash, as it pins every action, and whether Dependabot proposes updates for such a reference is to be checked.
- **Permissions and secrets.** A shared job should ask for no more than the project's job does now, and the ways a called workflow gets permissions and secrets from its caller are to be checked against that.
- **Room to adapt.** Inputs for what differs between projects, such as the package to build or an extra Rust target, the same way the packages take options.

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
