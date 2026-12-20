# claas.dev

My monorepo: the website at [claas.dev](https://claas.dev), and soon the rules, tools and guidelines I share between my projects. Why it's set up this way is in [`docs/decisions/`](docs/decisions/).

The website is in [`website/`](website/), built with [Astro](https://astro.build), and is a placeholder while I rebuild it. The packages are in [`packages/`](packages/), each with its own README, and published to npm under `@claas.dev`.

A change to a package comes with a changeset (`pnpm changeset`), which says what changed and how much, for its changelog and version (see [`docs/decisions/0005-changesets.md`](docs/decisions/0005-changesets.md)). Merging the "Version Packages" pull request stages the new versions on npm, and they're released once I approve them there with two-factor authentication. The steps, and how to add a package, are in [`docs/releasing.md`](docs/releasing.md).

```bash
pnpm install
```

```bash
pnpm dev
```

```bash
pnpm format:check && pnpm lint && pnpm typecheck && pnpm test && pnpm build:packages
```

Its own guidelines in [`docs/guidelines/`](docs/guidelines/) are copied from [`packages/guidelines/`](packages/guidelines/) by the package's `sync` (`pnpm guidelines`), and `pnpm test` fails when they're out of date, so edit them there.

The repository lints and formats itself with its own packages, loaded from their TypeScript through the `source` export condition that `nodeOptions` in [`pnpm-workspace.yaml`](pnpm-workspace.yaml) sets, so a change to a rule or a setting applies here without a build.

It needs the Node version in [`.node-version`](.node-version) and pnpm, which `packageManager` in [`package.json`](package.json) pins.

The Rust tools are in [`crates/`](crates/), starting with [`claas-dev-lint`](crates/lint/), which checks Rust for rules Clippy has no lint for. They need the toolchain [`rust-toolchain.toml`](rust-toolchain.toml) pins, which rustup installs by itself:

```bash
cargo fmt --check && cargo clippy --all-targets --locked -- --deny warnings && cargo test --locked && cargo run --locked --package claas-dev-lint -- .
```

## License

Apache 2.0, in [`LICENSE`](LICENSE).
