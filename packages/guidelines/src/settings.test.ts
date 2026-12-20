import { describe, expect, it } from "vitest";

import { read } from "./settings.ts";

const known = new Set(["principles", "rust"]);
const knownFiles = new Set(["clippy.toml"]);

describe("read", () => {
  it("reads the topics a project takes, with their paths", () => {
    const result = read(
      { topics: { principles: {}, rust: { paths: ["crates/**"] } } },
      known,
      knownFiles,
    );
    expect(result).toEqual({
      isOk: true,
      value: {
        topics: new Map([
          ["principles", {}],
          ["rust", { paths: ["crates/**"] }],
        ]),
        files: new Map(),
      },
    });
  });

  it("accepts a $schema key beside the topics", () => {
    expect(read({ $schema: "./schema.json", topics: {} }, known, knownFiles).isOk).toBe(true);
  });

  it("refuses settings without a topics object", () => {
    expect(read({}, known, knownFiles)).toEqual({
      isOk: false,
      errors: ['guidelines.json needs a "topics" object.'],
    });
    expect(read([], known, knownFiles).isOk).toBe(false);
  });

  it("refuses a topic that isn't shared, naming the shared ones", () => {
    expect(read({ topics: { solid: {} } }, known, knownFiles)).toEqual({
      isOk: false,
      errors: ['"solid" is not a shared topic. The shared topics are principles, rust.'],
    });
  });

  it("refuses keys it doesn't know, so a typo doesn't pass quietly", () => {
    expect(read({ topics: { rust: { path: [] } } }, known, knownFiles)).toEqual({
      isOk: false,
      errors: ['"rust" has keys sync doesn\'t know: path.'],
    });
    expect(read({ topic: {}, topics: {} }, known, knownFiles)).toEqual({
      isOk: false,
      errors: ["guidelines.json has keys sync doesn't know: topic."],
    });
  });

  it("refuses paths that aren't a list of strings", () => {
    expect(read({ topics: { rust: { paths: "crates/**" } } }, known, knownFiles).isOk).toBe(false);
    expect(read({ topics: { rust: { paths: [1] } } }, known, knownFiles).isOk).toBe(false);
  });

  it("reads why a project replaces shared settings", () => {
    const result = read(
      {
        topics: {},
        files: { "clippy.toml": { replaced: { "disallowed-names": { reason: "Why." } } } },
      },
      known,
      knownFiles,
    );
    expect(result).toEqual({
      isOk: true,
      value: {
        topics: new Map(),
        files: new Map([["clippy.toml", { replaced: new Map([["disallowed-names", "Why."]]) }]]),
      },
    });
  });

  it("refuses a file it doesn't share and a replacement without a reason", () => {
    expect(read({ topics: {}, files: { "rustfmt.toml": {} } }, known, knownFiles)).toEqual({
      isOk: false,
      errors: ['"rustfmt.toml" is not a shared settings file. The shared files are clippy.toml.'],
    });
    const withoutReason = { "clippy.toml": { replaced: { "disallowed-names": { reason: " " } } } };
    expect(read({ topics: {}, files: withoutReason }, known, knownFiles)).toEqual({
      isOk: false,
      errors: [
        '"clippy.toml": replacing "disallowed-names" needs { "reason": "…" } that says why.',
      ],
    });
  });

  it("reports every error at once", () => {
    const result = read({ topics: { solid: {}, rust: { paths: 1 } } }, known, knownFiles);
    expect(result).toEqual({ isOk: false, errors: [expect.any(String), expect.any(String)] });
  });
});
