import { RuleTester } from "oxlint/plugins-dev";
import { describe, it } from "vitest";

import rule from "./boolean-starts-with-auxiliary-verb.ts";

// RuleTester names and runs its own tests, and makes the assertions in them. Handing it Vitest's
// describe and it lets Vitest report them.
RuleTester.describe = (text, run) => {
  // oxlint-disable-next-line vitest/valid-title, vitest/valid-describe-callback -- RuleTester passes its own title and callback through.
  describe(text, run);
};
RuleTester.it = (text, run) => {
  // oxlint-disable-next-line vitest/valid-title, vitest/expect-expect -- RuleTester passes its own title through and asserts inside run.
  it(text, run);
};

new RuleTester().run("boolean-starts-with-auxiliary-verb", rule, {
  valid: [
    { code: "let isOpen: boolean = false;", filename: "open.ts" },
    "const isEmpty = items.length === 0;",
    "const hasName = names.has(name);",
    "const canSave = !isSaving;",
    {
      code: "function isTheme(value: unknown): value is Theme { return true; }",
      filename: "theme.ts",
    },
    {
      code: "function assertTheme(value: unknown): asserts value is Theme {}",
      filename: "theme.ts",
    },
    "const isFree = (slot) => slot.block === undefined;",
    { code: "function save(isForced: boolean) {}", filename: "save.ts" },
    "function save(isForced = false) {}",
    "class Dialog { isOpen = false; }",
    { code: "class Dialog { get isOpen(): boolean { return true; } }", filename: "dialog.ts" },
    {
      code: "type Options = { isDryRun: boolean; check(): boolean | undefined };",
      filename: "options.ts",
    },
    { code: "interface Slot { isFree(): boolean }", filename: "slot.ts" },
    // A function named for what it does may return whether it worked.
    { code: "function runCommand(command: string): boolean { return true; }", filename: "run.ts" },
    "const saveNow = () => store.has(key);",
    { code: "interface Store { save(): boolean }", filename: "store.ts" },
    // Not a boolean as far as the code says: no annotation, and a value that can be anything.
    "const selected = blocks.find((block) => block.id === id);",
    "const count = list.length;",
    "const name = first ?? 'none';",
    "const label = isOpen && 'Open';",
    "const isShown = dialog.isOpen;",
    // Constants in UPPER_CASE, destructured names and an object literal's properties are skipped.
    "const DEBUG = false;",
    "const { recursive } = options;",
    "mkdir(path, { recursive: true });",
  ],
  invalid: [
    { code: "let open: boolean = false;", errors: 1, filename: "open.ts" },
    { code: "let open = false;", errors: 1 },
    { code: "const empty = items.length === 0;", errors: 1 },
    { code: "const known = names.has(name);", errors: 1 },
    { code: "const missing = !value;", errors: 1 },
    { code: "const list = Array.isArray(value);", errors: 1 },
    { code: "const ready = isLoaded && !isFailed;", errors: 1 },
    { code: "const shown = dialog.isOpen;", errors: 1 },
    { code: "const vacant = (slot) => slot.block === undefined;", errors: 1 },
    { code: "const vacant = (slot): boolean => check(slot);", errors: 1, filename: "slot.ts" },
    {
      code: "function theme(value: unknown): value is Theme { return true; }",
      errors: 1,
      filename: "theme.ts",
    },
    { code: "function overlaps(a, b): boolean { return true; }", errors: 1, filename: "range.ts" },
    { code: "function save(force: boolean) {}", errors: 1, filename: "save.ts" },
    { code: "function save(force = false) {}", errors: 1 },
    { code: "const save = (force: boolean) => run(force);", errors: 1, filename: "save.ts" },
    {
      code: "class Store { constructor(private readonly persisted: boolean) {} }",
      errors: 1,
      filename: "store.ts",
    },
    { code: "class Dialog { open = false; }", errors: 1 },
    { code: "class Dialog { visible: boolean; }", errors: 1, filename: "dialog.ts" },
    {
      code: "class Dialog { get open(): boolean { return true; } }",
      errors: 1,
      filename: "dialog.ts",
    },
    { code: "type Options = { dryRun: boolean };", errors: 1, filename: "options.ts" },
    { code: "type Options = { ready: () => boolean };", errors: 1, filename: "options.ts" },
    { code: "interface Slot { vacant(): boolean }", errors: 1, filename: "slot.ts" },
    { code: "interface Store { save(force: boolean): void }", errors: 1, filename: "store.ts" },
    { code: "type Save = (force: boolean) => void;", errors: 1, filename: "save.ts" },
  ],
});
