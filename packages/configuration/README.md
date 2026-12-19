# @claas.dev/configuration

Shared settings for [oxlint](https://oxc.rs/docs/guide/usage/linter), [oxfmt](https://oxc.rs/docs/guide/usage/formatter) and TypeScript, for a project to build its own on. Every part can be used on its own, and whatever the project sets after it wins.

## oxlint

Strict on purpose: the correctness, suspicious, performance and pedantic categories are errors, type-aware rules are on, and every rule of [`@claas.dev/oxlint-plugin`](../oxlint-plugin/) is turned on and comes with it. It says nothing about where the code runs, so the project adds its `env`, its ignored files and its overrides. Type-aware rules need `oxlint-tsgolint` installed next to `oxlint`.

```ts
// oxlint.config.ts
import configuration from "@claas.dev/configuration/oxlint";
import { defineConfig } from "oxlint";

export default defineConfig({
  extends: [configuration],
  env: { browser: true },
});
```

## oxfmt

The formatter keeps its defaults and leaves Markdown and `pnpm-lock.yaml` alone. oxfmt has no `extends`, so spread the settings in, and add to the list of ignored files rather than replacing it.

```ts
// oxfmt.config.ts
import configuration from "@claas.dev/configuration/oxfmt";
import { defineConfig } from "oxfmt";

export default defineConfig({
  ...configuration,
  ignorePatterns: [...configuration.ignorePatterns, "drizzle/**"],
});
```

## TypeScript

`tsconfig/strict.json` holds the strict checks alone, for a project to add its target, libraries, module and types to. `tsconfig/node.json` adds those for code only Node runs.

```jsonc
// tsconfig.json
{
  "extends": "@claas.dev/configuration/tsconfig/node.json",
  "compilerOptions": { "noEmit": true },
  "include": ["src"],
}
```

## License

Apache 2.0, in [`LICENSE`](../../LICENSE) at the root of the repository, which pnpm packs into the package.
