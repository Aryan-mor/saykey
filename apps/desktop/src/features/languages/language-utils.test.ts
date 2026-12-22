import { describe, expect, it } from "vitest";
import type { Language } from "@/shared/ipc/generated/Language";
import { searchLanguages } from "./language-utils";

const langs: Language[] = [
  { code: "fa", name: "Persian", nativeName: "فارسی", rtl: true },
  { code: "fr", name: "French", nativeName: "Français", rtl: false },
];

describe("searchLanguages", () => {
  it("matches English names, native names and codes", () => {
    expect(searchLanguages(langs, "pers").map((l) => l.code)).toEqual(["fa"]);
    expect(searchLanguages(langs, "فار").map((l) => l.code)).toEqual(["fa"]);
    expect(searchLanguages(langs, "fr").map((l) => l.code)).toEqual(["fr"]);
  });

  it("returns nothing for an empty query", () => {
    expect(searchLanguages(langs, "  ")).toEqual([]);
  });
});
