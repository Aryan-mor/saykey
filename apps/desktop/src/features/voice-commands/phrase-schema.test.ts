import { describe, expect, it } from "vitest";
import { phrasesSchema } from "./phrase-schema";

const schema = phrasesSchema({ maxChars: 20, room: 3, taken: ["scratch that"] });

describe("phrasesSchema", () => {
  it("accepts one phrase in any script", () => {
    expect(schema.parse(" delete it ")).toEqual(["delete it"]);
    expect(schema.parse("پاک کن")).toEqual(["پاک کن"]);
  });

  it("splits at Latin and Persian commas and skips empty parts", () => {
    expect(schema.parse("delete it, undo,, ")).toEqual(["delete it", "undo"]);
    expect(schema.parse("پاک کن، حذف کن")).toEqual(["پاک کن", "حذف کن"]);
  });

  it("refuses empty, too long, taken, repeated and too many phrases", () => {
    for (const text of [" , ", "...", "x".repeat(21), "undo, Scratch that!", "a, A", "a,b,c,d"]) {
      expect(schema.safeParse(text).success).toBe(false);
    }
  });
});
