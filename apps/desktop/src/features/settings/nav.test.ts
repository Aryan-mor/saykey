import { describe, expect, it } from "vitest";
import { SETTINGS_PAGES } from "@/app/routes";
import { NAV, pageTrail } from "./nav";

describe("settings navigation", () => {
  it("lists every settings page once, in route order", () => {
    expect(NAV.flatMap((g) => g.items.map((i) => i.page))).toEqual([...SETTINGS_PAGES]);
  });

  it("names the group and page for the top bar", () => {
    expect(pageTrail("dictionary")).toEqual({ group: "Text", label: "Dictionary" });
  });
});
