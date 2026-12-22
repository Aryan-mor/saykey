import { describe, expect, it } from "vitest";
import { bindingKeys, desktopKeys, keyLabel } from "./hotkey-label";

describe("hotkey labels", () => {
  it("names keys", () => {
    expect(keyLabel(0x41)).toBe("A");
    expect(keyLabel(0x70)).toBe("F1");
    expect(keyLabel(0x20)).toBe("Space");
  });

  it("orders modifiers like Windows", () => {
    const altShiftD = { ctrl: false, win: false, alt: true, shift: true, key: 0x44 };
    expect(bindingKeys(altShiftD, "windows")).toEqual(["Alt", "Shift", "D"]);
  });

  it("names modifiers as the system does", () => {
    const chord = { ctrl: true, win: true, alt: false, shift: false, key: null };
    expect(bindingKeys(chord, "windows")).toEqual(["Ctrl", "Win"]);
    expect(bindingKeys(chord, "linux")).toEqual(["Ctrl", "Super"]);
    expect(bindingKeys(chord, "macos")).toEqual(["⌃ Control", "⌘ Command"]);
  });

  it("splits the wording of GNOME and KDE", () => {
    expect(desktopKeys("Press <Control><Super>space")).toEqual(["Control", "Super", "space"]);
    expect(desktopKeys("Ctrl+Meta+Space")).toEqual(["Ctrl", "Meta", "Space"]);
    expect(desktopKeys(null)).toEqual(["your shortcut"]);
  });
});
