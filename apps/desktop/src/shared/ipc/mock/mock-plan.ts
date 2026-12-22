import type { Artifact } from "../generated/Artifact";
import type { Catalog } from "../generated/Catalog";
import type { Plan } from "../generated/Plan";

const covering = (packs: Artifact[], uncovered: Set<string>, preferQuality: boolean) =>
  packs
    .map((p) => ({ pack: p, gain: p.langs.filter((l) => uncovered.has(l)).length }))
    .filter((c) => c.gain > 0)
    .sort((a, b) => {
      if (preferQuality && a.pack.dedicated !== b.pack.dedicated) {
        return a.pack.dedicated ? -1 : 1;
      }
      return b.gain - a.gain || a.pack.gz.bytes - b.pack.gz.bytes;
    })[0]?.pack;

/** A greedy stand-in for the Rust set-cover selection, for the browser preview only. */
export const mockSelect = (catalog: Catalog, langs: string[], preferQuality: boolean): Plan => {
  const asr = catalog.artifacts.filter((a) => a.kind === "asr");
  const uncovered = new Set(langs);
  const chosen: Artifact[] = [];
  for (let next = covering(asr, uncovered, preferQuality); next;) {
    chosen.push(next);
    next.langs.forEach((l) => uncovered.delete(l));
    next = covering(asr, uncovered, preferQuality);
  }
  const routes: Record<string, string> = {};
  const sessions: Record<string, string[]> = {};
  for (const lang of langs) {
    const pack = chosen.find((p) => p.langs.includes(lang));
    if (pack) {
      routes[lang] = pack.id;
      sessions[pack.id] = [...(sessions[pack.id] ?? []), lang];
    }
  }
  const shared = catalog.artifacts.filter((a) => a.required);
  const all = chosen.length > 0 ? [...shared, ...chosen] : [];
  return {
    packs: chosen.map((p) => p.id),
    routing: { routes, sessions },
    missing: [...uncovered],
    downloadBytes: all.reduce((sum, a) => sum + a.gz.bytes, 0),
    ramMiB: all.reduce((sum, a) => sum + a.ramMiB, 0),
  };
};
