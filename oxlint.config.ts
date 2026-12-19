import configuration from "@claas.dev/configuration/oxlint";
import { defineConfig } from "oxlint";

// The repository lints itself with its own configuration and rules. The lint script sets the
// "source" condition, so both load from their TypeScript, and a change applies here at once,
// without a build.
export default defineConfig({
  extends: [configuration],
  env: { node: true },
  ignorePatterns: ["**/dist/**", "website/.astro/**"],
});
