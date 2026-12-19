import type { OxfmtConfig } from "oxfmt";

/**
 * The formatter keeps its defaults: 100 columns, double quotes, trailing commas. oxfmt has no
 * `extends`, so a project spreads this into its own config, and adds to `ignorePatterns` with
 * `[...configuration.ignorePatterns, "…"]`.
 */
const configuration = {
  ignorePatterns: [
    // Tables and long lines in the docs stay as written.
    "**/*.md",
    // pnpm writes it and would only undo the formatting.
    "pnpm-lock.yaml",
  ],
} satisfies OxfmtConfig;

export default configuration;
