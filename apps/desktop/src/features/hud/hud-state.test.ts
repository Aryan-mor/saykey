import { describe, expect, it } from "vitest";
import type { HudEvent } from "@/shared/ipc/generated/HudEvent";
import { HIDDEN_VIEW, reduceHud } from "./hud-state";

const send = (events: HudEvent[]) =>
  events.reduce((v, event) => reduceHud(v, { event, ttlMs: null }), HIDDEN_VIEW);

describe("reduceHud", () => {
  it("starts fresh on listening and follows the preview", () => {
    const v = send([
      { kind: "listening", lang: null, pinned: false, rtl: false },
      { kind: "preview", committed: "hello", open: "wor", tail: "", lang: "en", rtl: false },
    ]);
    expect(v.visible).toBe(true);
    expect(v.committed).toBe("hello");
    expect(v.lang).toBe("en");
  });

  it("counts language switches and shows finals", () => {
    const v = send([
      { kind: "listening", lang: "en", pinned: false, rtl: false },
      { kind: "language", lang: "fa", switched: true, rtl: true },
      { kind: "copied", reason: "elevated" },
    ]);
    expect(v.switches).toBe(1);
    expect(v.rtl).toBe(true);
    expect(v.phase).toBe("final");
    expect(v.final?.title).toContain("Ctrl+V");
  });

  it("clears the previous transcript when a new recording starts", () => {
    const v = send([
      { kind: "listening", lang: "en", pinned: false, rtl: false },
      { kind: "preview", committed: "old", open: "", tail: "", lang: "en", rtl: false },
      { kind: "inserted", text: "old" },
      { kind: "listening", lang: "en", pinned: false, rtl: false },
    ]);
    expect(v.committed).toBe("");
    expect(v.final).toBeNull();
  });

  it("pins a chosen language and goes back to auto", () => {
    const listening: HudEvent = { kind: "listening", lang: null, pinned: false, rtl: false };
    const pinned = send([listening, { kind: "pinned", lang: "fa", rtl: true }]);
    expect([pinned.lang, pinned.pinned, pinned.rtl]).toEqual(["fa", true, true]);
    const auto = send([
      listening,
      { kind: "pinned", lang: "fa", rtl: true },
      { kind: "pinned", lang: null, rtl: false },
    ]);
    expect([auto.lang, auto.pinned]).toEqual([null, false]);
  });

  it("hides", () => {
    expect(
      send([{ kind: "listening", lang: null, pinned: false, rtl: false }, { kind: "hidden" }])
        .visible,
    ).toBe(false);
  });
});
