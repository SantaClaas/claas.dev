import { describe, expect, it } from "vitest";

import { parseReason } from "./reason.ts";

describe("parseReason", () => {
  it("takes text that says something", () => {
    expect(parseReason("The project names its examples foo.")).toBe(
      "The project names its examples foo.",
    );
  });

  it("refuses blank text and anything that isn't text", () => {
    for (const value of ["", "  \n", 42, undefined, null, { reason: "nested" }]) {
      expect(parseReason(value)).toBeUndefined();
    }
  });
});
