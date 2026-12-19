# claas.dev

My monorepo: the website at [claas.dev](https://claas.dev), and soon the rules, tools and guidelines I share between my projects. Why it's set up this way is in [`docs/decisions/`](docs/decisions/).

The website is in [`website/`](website/), built with [Astro](https://astro.build), and is a placeholder while I rebuild it. The packages are in [`packages/`](packages/), each with its own README, and published to npm under `@claas.dev`.

A change to a package comes with a changeset (`pnpm changeset`), which says what changed and how much, for its changelog and version (see [`docs/decisions/0005-changesets.md`](docs/decisions/0005-changesets.md)). Merging the "Version Packages" pull request stages the new versions on npm, and they're released once I approve them there with two-factor authentication (`npm stage list`, then `npm stage approve <stage-id>`; see [`docs/decisions/0008-releases.md`](docs/decisions/0008-releases.md)).

```bash
pnpm install
```

```bash
pnpm dev
```

```bash
pnpm format:check && pnpm lint && pnpm typecheck && pnpm test && pnpm build:packages
```

The repository lints and formats itself with its own packages, loaded from their TypeScript through the `source` export condition that `nodeOptions` in [`pnpm-workspace.yaml`](pnpm-workspace.yaml) sets, so a change to a rule or a setting applies here without a build.

It needs the Node version in [`.node-version`](.node-version) and pnpm, which `packageManager` in [`package.json`](package.json) pins.

## License

Apache 2.0, in [`LICENSE`](LICENSE).
