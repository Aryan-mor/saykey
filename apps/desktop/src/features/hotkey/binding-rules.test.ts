import { describe, expect, it } from "vitest";
import { bindingProblem } from "./binding-rules";

const chord = (
  parts: Partial<{ ctrl: boolean; win: boolean; alt: boolean; shift: boolean; key: number | null }>,
) => ({
  ctrl: false,
  win: false,
  alt: false,
  shift: false,
  key: null,
  ...parts,
});

describe("bindingProblem", () => {
  it("accepts modifier chords and standalone keys", () => {
    expect(bindingProblem(chord({ ctrl: true, win: true }))).toBeNull();
    expect(bindingProblem(chord({ key: 0xa5 }))).toBeNull();
    expect(bindingProblem(chord({ alt: true, shift: true, key: 0x44 }))).toBeNull();
  });

  it("rejects plain keys, shift+key and everyday shortcuts", () => {
    expect(bindingProblem(chord({ key: 0x41 }))).not.toBeNull();
    expect(bindingProblem(chord({ shift: true, key: 0x41 }))).not.toBeNull();
    expect(bindingProblem(chord({ ctrl: true, key: 0x43 }))).not.toBeNull();
    expect(bindingProblem(chord({ win: true, key: 0x4c }))).not.toBeNull();
  });
});
