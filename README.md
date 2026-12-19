# claas.dev

My monorepo: the website at [claas.dev](https://claas.dev), and soon the rules, tools and guidelines I share between my projects. Why it's set up this way is in [`docs/decisions/`](docs/decisions/).

The website is in [`website/`](website/), built with [Astro](https://astro.build), and is a placeholder while I rebuild it.

```bash
pnpm install
```

```bash
pnpm dev
```

It needs the Node version in [`.node-version`](.node-version) and pnpm, which `packageManager` in [`package.json`](package.json) pins.
