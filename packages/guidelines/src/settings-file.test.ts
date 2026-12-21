import { readFile } from "node:fs/promises";

import { describe, expect, it } from "vitest";

import { build, nameAdditions, readKeys } from "./settings-file.ts";
import { parseReason, type Reason } from "./reason.ts";
import type { FileSettings } from "./settings.ts";

const clippy = {
  name: "clippy.toml",
  text: [
    "# Tests may panic.",
    "allow-unwrap-in-tests = true",
    "allow-expect-in-tests = true",
    "",
    "# No binding named kind.",
    'disallowed-names = ["..", "kind"]',
    "",
  ].join("\n"),
};
const noReasons: FileSettings = { replaced: new Map() };

function createReasons(entries: readonly (readonly [string, string])[]): FileSettings {
  const replaced = new Map<string, Reason>();
  for (const [key, text] of entries) {
    const reason = parseReason(text);
    if (reason === undefined) throw new Error(`"${text}" is blank.`);

    replaced.set(key, reason);
  }

  return { replaced };
}

/** The text sync would write, or the errors as text, so a test compares one string. */
function writeContent(settings: FileSettings, additions?: string): string {
  const result = build(clippy, settings, additions);
  if (!result.isOk) return result.errors.join("\n");

  return result.value.type === "file" ? result.value.content : "";
}

describe("nameAdditions", () => {
  it("puts in-this-project before the extension", () => {
    expect(nameAdditions("clippy.toml")).toBe("clippy.in-this-project.toml");
  });
});

describe("build", () => {
  it("copies the shared settings under a note on where to change them", () => {
    const content = writeContent(noReasons);
    expect(content).toMatch(/^# Copied from @claas.dev\/guidelines/u);
    expect(content).toContain("allow-unwrap-in-tests = true");
    expect(build(clippy, noReasons)).toMatchObject({ isOk: true, value: { path: "clippy.toml" } });
  });

  it("appends the project's own settings", () => {
    expect(writeContent(noReasons, "too-many-lines-threshold = 80\n")).toMatch(
      /\n# In this project\n\ntoo-many-lines-threshold = 80\n$/u,
    );
  });

  it("leaves out a shared setting the project replaces, with its comment when it's alone", () => {
    const reasons = createReasons([["disallowed-names", "Uses kind for a parser's token."]]);
    const content = writeContent(reasons, 'disallowed-names = [".."]\n');
    expect(content).not.toContain('"kind"');
    expect(content).not.toContain("No binding named kind.");
    expect(content).toContain("This project replaces disallowed-names");
    expect(readKeys(content)).toEqual([
      "allow-unwrap-in-tests",
      "allow-expect-in-tests",
      "disallowed-names",
    ]);
  });

  it("refuses a replaced setting without a reason", () => {
    expect(build(clippy, noReasons, 'disallowed-names = [".."]\n').isOk).toBe(false);
    expect(writeContent(noReasons, 'disallowed-names = [".."]\n')).toContain(
      'replaces the shared "disallowed-names"',
    );
  });

  it("refuses a reason for a setting the project doesn't replace", () => {
    const reasons = createReasons([["allow-panic-in-tests", "Old."]]);
    expect(build(clippy, reasons).isOk).toBe(false);
    expect(writeContent(reasons)).toContain('replacing "allow-panic-in-tests"');
  });
});

/** Whether a line of a settings file is neither blank nor a comment. */
function isSettingLine(line: string): boolean {
  return line !== "" && !line.startsWith("#");
}

describe("the shared settings files", () => {
  it("hold one top-level setting per line, so sync can replace one", async () => {
    const text = await readFile(new URL("../settings/clippy.toml", import.meta.url), "utf8");
    const others = text
      .split("\n")
      .values()
      .filter((line) => isSettingLine(line))
      .filter((line) => !/^[A-Za-z0-9_-]+ = [^\n]+$/u.test(line))
      .toArray();
    expect(others).toEqual([]);
  });
});
