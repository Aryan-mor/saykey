import { describe, expect, it } from "vitest";
import type { Catalog } from "@/shared/ipc/generated/Catalog";
import type { Plan } from "@/shared/ipc/generated/Plan";
import { installProgress } from "./model-progress";

const artifact = (id: string, bytes: number, required: boolean): Catalog["artifacts"][number] => ({
  id,
  kind: required ? "vad" : "asr",
  file: `${id}.bin`,
  langs: [],
  gz: { bytes, sha256: "" },
  raw: null,
  ramMiB: 1,
  wer: {},
  dedicated: false,
  required,
  license: "MIT",
});

const catalog: Catalog = {
  schema: 1,
  catalogVersion: "test",
  source: { repo: "r", revision: "v", pathPrefix: "models" },
  artifacts: [artifact("vad", 100, true), artifact("asr/en", 900, false)],
  languages: [],
  langAliases: {},
};

const plan: Plan = {
  packs: ["asr/en"],
  routing: { routes: {}, sessions: {} },
  missing: [],
  downloadBytes: 1000,
  ramMiB: 2,
};

describe("installProgress", () => {
  it("sums downloaded bytes across the shared models and packs", () => {
    const p = installProgress(catalog, plan, {
      vad: { kind: "installed" },
      "asr/en": { kind: "downloading", done: 450, total: 900 },
    });
    expect(p.doneBytes).toBe(550);
    expect(p.totalBytes).toBe(1000);
    expect(p.active).toBe(true);
    expect(p.complete).toBe(false);
  });

  it("is complete when everything is installed, and reports failures", () => {
    expect(
      installProgress(catalog, plan, {
        vad: { kind: "installed" },
        "asr/en": { kind: "installed" },
      }).complete,
    ).toBe(true);
    const failed = installProgress(catalog, plan, {
      "asr/en": { kind: "failed", message: "offline" },
    });
    expect(failed.failed).toEqual([{ id: "asr/en", message: "offline" }]);
  });

  it("needs nothing for an empty plan", () => {
    const empty = { ...plan, packs: [] };
    expect(installProgress(catalog, empty, {}).ids).toEqual([]);
  });
});
