import { describe, expect, it } from "vitest";
import { formatBytes, formatDuration, formatPercent } from "./format";

describe("format", () => {
  it("formats bytes with sensible precision", () => {
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(62_386_224)).toBe("59.5 MB");
    expect(formatBytes(200 * 1024 * 1024)).toBe("200 MB");
  });

  it("formats durations", () => {
    expect(formatDuration(4200)).toBe("4.2 s");
    expect(formatDuration(95_000)).toBe("1:35");
  });

  it("formats percentages", () => {
    expect(formatPercent(0.8)).toBe("80%");
  });
});
