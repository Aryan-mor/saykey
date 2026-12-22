import { describe, expect, it } from "vitest";
import { parseRoute, routeHash } from "./routes";

describe("routes", () => {
  it("parses settings pages and onboarding", () => {
    expect(parseRoute("#/settings/hotkey")).toEqual({ name: "settings", page: "hotkey" });
    expect(parseRoute("settings/languages")).toEqual({ name: "settings", page: "languages" });
    expect(parseRoute("#/onboarding")).toEqual({ name: "onboarding" });
  });

  it("falls back to General for anything else", () => {
    expect(parseRoute("#/settings/nope")).toEqual({ name: "settings", page: "general" });
    expect(parseRoute("")).toEqual({ name: "settings", page: "general" });
  });

  it("round-trips", () => {
    expect(parseRoute(routeHash({ name: "settings", page: "about" }))).toEqual({
      name: "settings",
      page: "about",
    });
  });
});
