import configuration from "@claas.dev/configuration/oxfmt";
import { defineConfig } from "oxfmt";

// Formatted with the shared settings, loaded from their TypeScript as in oxlint.config.ts.
export default defineConfig({
  ...configuration,
  ignorePatterns: [...configuration.ignorePatterns, "**/dist/**", "website/.astro/**"],
});
