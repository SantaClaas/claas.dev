import { describe, expect, it } from "vitest";

import { build, type Entry, type Topic } from "./copy.ts";

const principles: Topic = {
  name: "principles",
  title: "Principles",
  description: "Always.",
  paths: [],
  text: "# Principles\n\nText.\n",
};
const rust: Topic = {
  name: "rust",
  title: "Rust",
  description: "Rust files.",
  paths: ["**/*.rs", "Cargo.toml"],
  text: "# Rust\n\nText.",
};
const takesRust = { topics: new Map([["rust", {}]]), files: new Map() };

/** The text of each entry sync writes, leaving out the links. */
function readContents(entries: readonly Entry[]): string[] {
  return entries.flatMap((entry) => ("content" in entry ? [entry.content] : []));
}

describe("build", () => {
  it("copies only the topics the project takes", () => {
    const entries = build([principles, rust], takesRust, new Map());
    expect(entries.map((entry) => entry.path)).toEqual([
      "docs/guidelines/rust.md",
      ".claude/rules/rust.md",
      ".agents/rules/rust.md",
    ]);
  });

  it("writes the paths as front matter, then the note, then the text", () => {
    const [copy] = build([rust], takesRust, new Map());
    expect(copy).toEqual({
      type: "file",
      path: "docs/guidelines/rust.md",
      content: [
        "---",
        "paths:",
        '  - "**/*.rs"',
        '  - "Cargo.toml"',
        "---",
        "",
        "<!-- Copied from @claas.dev/guidelines by `claas-dev-guidelines sync`; don't edit it here.",
        "Change the shared text in claas.dev (packages/guidelines/guidelines/rust.md), and this project's",
        "additions in rust.in-this-project.md beside this file. -->",
        "",
        "# Rust",
        "",
        "Text.",
        "",
      ].join("\n"),
    });
  });

  it("writes no front matter for a topic that always applies", () => {
    const entries = build(
      [principles],
      { topics: new Map([["principles", {}]]), files: new Map() },
      new Map(),
    );
    expect(readContents(entries)[0]?.startsWith("<!-- Copied")).toBe(true);
  });

  it("takes the project's paths over the topic's own", () => {
    const settings = { topics: new Map([["rust", { paths: ["server/**"] }]]), files: new Map() };
    const [copy, agentRule] = readContents(build([rust], settings, new Map()));
    expect(copy?.startsWith('---\npaths:\n  - "server/**"\n---\n')).toBe(true);
    expect(agentRule?.includes('globs: "server/**"\n')).toBe(true);
  });

  it("appends the project's additions under a heading of their own", () => {
    const additions = new Map([["rust", "\nThe server is in `server/`.\n\n"]]);
    const [copy] = readContents(build([rust], takesRust, additions));
    expect(copy?.endsWith("Text.\n\n## In this project\n\nThe server is in `server/`.\n")).toBe(
      true,
    );
  });

  it("links Claude Code's rule to the copy", () => {
    const [, link] = build([rust], takesRust, new Map());
    expect(link).toEqual({
      type: "link",
      path: ".claude/rules/rust.md",
      target: "../../docs/guidelines/rust.md",
    });
  });

  it("points other agents at the copy, always or by the same paths", () => {
    const settings = {
      topics: new Map([
        ["principles", {}],
        ["rust", {}],
      ]),
      files: new Map(),
    };
    const entries = build([principles, rust], settings, new Map());
    const agentRules = readContents(entries.filter((entry) => entry.path.startsWith(".agents/")));
    expect(agentRules.map((content) => content.split("\n").slice(0, 5))).toEqual([
      [
        "---",
        "trigger: always_on",
        'description: "Always."',
        "---",
        expect.stringMatching(
          /^Read @\.\.\/\.\.\/docs\/guidelines\/principles\.md before writing or reviewing code\./u,
        ),
      ],
      ["---", "trigger: glob", 'globs: "**/*.rs, Cargo.toml"', 'description: "Rust files."', "---"],
    ]);
  });
});
