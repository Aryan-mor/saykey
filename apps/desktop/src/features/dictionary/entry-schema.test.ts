import { describe, expect, it } from "vitest";
import { entrySchema } from "./entry-schema";

const existing = [{ id: "1", from: "saykey", to: "Saykey", lang: null, caseSensitive: false }];

describe("entrySchema", () => {
  it("trims and accepts a new entry", () => {
    const r = entrySchema(10, existing).safeParse({
      from: " gh ",
      to: "GitHub",
      lang: null,
      caseSensitive: false,
    });
    expect(r.success && r.data.from).toBe("gh");
  });

  it("refuses empty, too long and duplicate entries", () => {
    const schema = entrySchema(10, existing);
    expect(schema.safeParse({ from: "", to: "x", lang: null, caseSensitive: false }).success).toBe(
      false,
    );
    expect(
      schema.safeParse({ from: "x", to: "x".repeat(11), lang: null, caseSensitive: false }).success,
    ).toBe(false);
    expect(
      schema.safeParse({ from: "SAYKEY", to: "x", lang: null, caseSensitive: false }).success,
    ).toBe(false);
  });
});
