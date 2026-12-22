import { describe, expect, it } from "vitest";
import { bindingLabel, keyLabel } from "./hotkey-label";

describe("hotkey labels", () => {
  it("names keys", () => {
    expect(keyLabel(0x41)).toBe("A");
    expect(keyLabel(0x70)).toBe("F1");
    expect(keyLabel(0x20)).toBe("Space");
  });

  it("orders modifiers like Windows", () => {
    expect(bindingLabel({ ctrl: true, win: true, alt: false, shift: false, key: null })).toBe(
      "Ctrl + Win",
    );
    expect(bindingLabel({ ctrl: false, win: false, alt: true, shift: true, key: 0x44 })).toBe(
      "Alt + Shift + D",
    );
  });
});
