import { describe, expect, it } from "vitest";
import { commandName } from "./transport";

describe("commandName", () => {
  it("maps camelCase to the Rust function name", () => {
    expect(commandName("saveSettings")).toBe("save_settings");
    expect(commandName("recordHotkeyStart")).toBe("record_hotkey_start");
    expect(commandName("quit")).toBe("quit");
  });
});
