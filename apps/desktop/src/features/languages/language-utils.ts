import type { Catalog } from "@/shared/ipc/generated/Catalog";
import type { Language } from "@/shared/ipc/generated/Language";

/** Languages some speech pack covers, by English name. */
export const supportedLanguages = (catalog: Catalog): Language[] => {
  const covered = new Set(
    catalog.artifacts.filter((a) => a.kind === "asr").flatMap((a) => a.langs),
  );
  return catalog.languages
    .filter((l) => covered.has(l.code))
    .sort((a, b) => a.name.localeCompare(b.name));
};

/** `"fa"` → `"Persian"`. */
export const languageName = (catalog: Catalog, code: string): string =>
  catalog.languages.find((l) => l.code === code)?.name ?? code.toUpperCase();

/** Languages whose name, native name or code contains `query`. */
export const searchLanguages = (languages: Language[], query: string): Language[] => {
  const q = query.trim().toLowerCase();
  if (q === "") {
    return [];
  }
  return languages.filter(
    (l) =>
      l.code === q || l.name.toLowerCase().includes(q) || l.nativeName.toLowerCase().includes(q),
  );
};

/** Commonly dictated languages, shown before the user searches. */
export const POPULAR = [
  "en",
  "es",
  "fr",
  "de",
  "fa",
  "ar",
  "ru",
  "zh",
  "hi",
  "pt",
  "it",
  "tr",
  "ja",
  "ko",
  "uk",
  "nl",
] as const;
