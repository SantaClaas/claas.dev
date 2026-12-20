import { describe, expect, it } from "vitest";

import { read } from "./settings.ts";

const known = new Set(["principles", "rust"]);

describe("read", () => {
  it("reads the topics a project takes, with their paths", () => {
    const result = read({ topics: { principles: {}, rust: { paths: ["crates/**"] } } }, known);
    expect(result).toEqual({
      isOk: true,
      value: {
        topics: new Map([
          ["principles", {}],
          ["rust", { paths: ["crates/**"] }],
        ]),
      },
    });
  });

  it("accepts a $schema key beside the topics", () => {
    expect(read({ $schema: "./schema.json", topics: {} }, known).isOk).toBe(true);
  });

  it("refuses settings without a topics object", () => {
    expect(read({}, known)).toEqual({
      isOk: false,
      errors: ['guidelines.json needs a "topics" object.'],
    });
    expect(read([], known).isOk).toBe(false);
  });

  it("refuses a topic that isn't shared, naming the shared ones", () => {
    expect(read({ topics: { solid: {} } }, known)).toEqual({
      isOk: false,
      errors: ['"solid" is not a shared topic. The shared topics are principles, rust.'],
    });
  });

  it("refuses keys it doesn't know, so a typo doesn't pass quietly", () => {
    expect(read({ topics: { rust: { path: [] } } }, known)).toEqual({
      isOk: false,
      errors: ['"rust" has keys sync doesn\'t know: path.'],
    });
    expect(read({ topic: {}, topics: {} }, known)).toEqual({
      isOk: false,
      errors: ["guidelines.json has keys sync doesn't know: topic."],
    });
  });

  it("refuses paths that aren't a list of strings", () => {
    expect(read({ topics: { rust: { paths: "crates/**" } } }, known).isOk).toBe(false);
    expect(read({ topics: { rust: { paths: [1] } } }, known).isOk).toBe(false);
  });

  it("reports every error at once", () => {
    const result = read({ topics: { solid: {}, rust: { paths: 1 } } }, known);
    expect(result).toEqual({ isOk: false, errors: [expect.any(String), expect.any(String)] });
  });
});
