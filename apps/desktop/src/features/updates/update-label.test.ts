import { describe, expect, it } from "vitest";
import { updateMessage } from "./update-label";

const ready = { kind: "ready", version: "1.2.0", automatic: true } as const;

describe("updateMessage", () => {
  it("says nothing before the first check", () => {
    expect(updateMessage({ kind: "idle" }, { os: "windows", updatesOn: true })).toBeNull();
  });

  it("promises an install only while automatic updates are on", () => {
    expect(updateMessage(ready, { os: "windows", updatesOn: true })).toContain("close this window");
    expect(updateMessage(ready, { os: "windows", updatesOn: false })).toBe("Sayra 1.2.0 is ready.");
  });

  it("warns about typing access on macOS only", () => {
    const status = { ...ready, automatic: false };
    expect(updateMessage(status, { os: "macos", updatesOn: true })).toContain("typing access");
    expect(updateMessage(status, { os: "linux", updatesOn: true })).toBe("Sayra 1.2.0 is ready.");
  });
});
