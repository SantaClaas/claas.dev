import { fileURLToPath } from "node:url";
import type { OxlintConfig } from "oxlint";

/**
 * The plugin is resolved from here, not from the project, so a project only depends on this
 * package. The path is absolute because oxlint resolves a relative one from the project's config.
 */
const pluginPath = fileURLToPath(import.meta.resolve("@claas.dev/oxlint-plugin"));

/**
 * Strict on purpose: every category that finds mistakes is an error. Where a rule doesn't apply to
 * one line, disable it there with a reason after "--", which `claas.dev/require-reason` checks.
 * Type-aware rules (floating promises, unsafe `any` and so on) need oxlint-tsgolint.
 *
 * Says nothing about where the code runs: a project adds its `env`, its ignored files and its
 * overrides, and anything it sets after this wins.
 */
const configuration: OxlintConfig = {
  plugins: ["typescript", "unicorn", "oxc", "import", "promise", "vitest", "jsx-a11y", "jsdoc"],
  jsPlugins: [pluginPath],
  categories: {
    correctness: "error",
    suspicious: "error",
    perf: "error",
    pedantic: "error",
  },
  options: {
    typeAware: true,
    reportUnusedDisableDirectives: "error",
  },
  rules: {
    // JSDoc describes what the name and the type don't say, so only where that's needed: a tag
    // that's there has to exist, and a @param needs its name and a description.
    "jsdoc/require-param": "off",
    "jsdoc/require-returns": "off",
    "jsdoc/require-yields": "off",
    // TypeScript has the types; a copy in braces only goes stale.
    "jsdoc/require-param-type": "off",
    "jsdoc/require-returns-type": "off",
    "jsdoc/require-yields-type": "off",
    // @mustUse marks a function whose result has to be used, for the must-use check.
    "jsdoc/check-tag-names": ["error", { definedTags: ["mustUse"] }],
    "jsdoc/require-param-name": "error",
    "jsdoc/require-param-description": "error",
    "jsdoc/require-returns-description": "error",
    // Long numbers in groups of three from five digits (10_000), and hexadecimal in groups of four
    // (0x811c_9dc5), as Clippy has Rust write them.
    "unicorn/numeric-separators-style": ["error", { hexadecimal: { groupLength: 4 } }],

    "claas.dev/blank-line-after-scope": "error",
    "claas.dev/boolean-starts-with-auxiliary-verb": "error",
    "claas.dev/function-starts-with-verb": "error",
    "claas.dev/no-else": "error",
    "claas.dev/no-intermediate-array": "error",
    "claas.dev/no-kind": "error",
    "claas.dev/no-repeated-name": "error",
    "claas.dev/no-shared-noun": "error",
    "claas.dev/no-shared-prefix": "error",
    "claas.dev/one-operation-per-try": "error",
    "claas.dev/prefer-using": "error",
    "claas.dev/require-reason": "error",
    "claas.dev/shorter-branch-first": "error",

    // Temporal replaces Date: it keeps instants, dates and times with and without a time zone apart,
    // and its values don't change. The type is banned too, so no API of ours takes or returns one.
    "no-restricted-globals": [
      "error",
      {
        name: "Date",
        message:
          "Use Temporal instead: Temporal.Now.instant() for now, and Temporal.Instant, PlainDate or ZonedDateTime for values.",
      },
    ],
    "typescript/no-restricted-types": [
      "error",
      {
        types: {
          Date: "Use a Temporal type instead: Temporal.Instant, PlainDate or ZonedDateTime.",
        },
      },
    ],
    // A ternary chooses between two values; a third choice reads better as an early return.
    "no-nested-ternary": "error",
    // A using declaration that only cleans up when its scope ends is never read, and TypeScript
    // only allows that when its name starts with "_" (`using _ending`). Elsewhere a leading or
    // trailing underscore stays an error.
    "no-underscore-dangle": ["error", { allowInUsingDeclarations: true }],
    // Everything is declared above its first use, so a file reads bottom-up. Type references count.
    "no-use-before-define": [
      "error",
      {
        functions: true,
        classes: true,
        variables: true,
        typedefs: true,
        enums: true,
        ignoreTypeReferences: false,
        allowNamedExports: false,
      },
    ],
    // No type assertions: `as`, `<T>` and `!` are errors, so an exception needs a disable comment
    // with its reason. `as const` is still allowed.
    "typescript/consistent-type-assertions": ["error", { assertionStyle: "never" }],
    "typescript/no-non-null-assertion": "error",
    // Covered by the rule above, which already makes every assertion an explained exception.
    "typescript/no-unsafe-type-assertion": "off",
    "typescript/ban-ts-comment": [
      "error",
      {
        "ts-expect-error": "allow-with-description",
        "ts-ignore": true,
        "ts-nocheck": true,
        "ts-check": false,
        minimumDescriptionLength: 10,
      },
    ],
    "typescript/no-explicit-any": "error",
    "typescript/explicit-module-boundary-types": "error",
    eqeqeq: "error",
    "no-var": "error",
    "prefer-const": "error",
    // Asks for deeply readonly parameters, which DOM and library objects can't be. Arrays that
    // must not change are `readonly` in their types instead.
    "typescript/prefer-readonly-parameter-types": "off",
    // `void` in front of an awaited call is how a thrown-away result says it's on purpose, and this
    // rule only allows it in front of a call itself.
    "typescript/no-meaningless-void-operator": "off",
    // Modules are split by meaning, not by size, so limits on lines, functions, classes or imports
    // would push splits for the wrong reason.
    "max-lines": "off",
    "max-lines-per-function": "off",
    "max-classes-per-file": "off",
    "import/max-dependencies": "off",
    // Imports name the file in full, as Node's type stripping needs, so any module can run there
    // as it is.
    "import/extensions": ["error", "always", { ignorePackages: true }],
  },
  env: {
    builtin: true,
  },
};

export default configuration;
