import catalogJson from "@catalog/catalog.json";
import { z } from "zod";
import type { Catalog } from "../generated/Catalog";
import defaultSettingsJson from "../generated/default-settings.json";
import type { Settings } from "../generated/Settings";
import uiLimitsJson from "../generated/ui-limits.json";
import type { UiLimits } from "../generated/UiLimits";

const insertMethod = z.enum(["auto", "paste", "type"]);
const blob = z.object({ bytes: z.number(), sha256: z.string() });

/** The settings shape; typed against the generated `Settings` so the two cannot drift. */
export const settingsSchema: z.ZodType<Settings> = z.object({
  onboardingDone: z.boolean(),
  general: z.object({
    startWithWindows: z.boolean(),
    launchHidden: z.boolean(),
    sounds: z.boolean(),
    hudPosition: z.enum(["bottom", "top"]),
    theme: z.enum(["system", "light", "dark"]),
  }),
  hotkey: z.object({
    binding: z.object({
      ctrl: z.boolean(),
      win: z.boolean(),
      alt: z.boolean(),
      shift: z.boolean(),
      key: z.number().nullable(),
    }),
    holdThresholdMs: z.number(),
    mode: z.enum(["holdAndTap", "holdOnly", "toggleOnly"]),
    eouAutoStop: z.boolean(),
    eouSilenceMs: z.number(),
    paused: z.boolean(),
    mouseChord: z.boolean(),
  }),
  microphone: z.object({ deviceId: z.string().nullable(), keepWarm: z.boolean() }),
  languages: z.object({
    selected: z.array(z.string()),
    preferQuality: z.boolean(),
    residency: z.enum(["keepAll", "lowMemory"]),
    lidConfidence: z.number(),
    pinned: z.string().nullable(),
    appLanguages: z.array(z.object({ exe: z.string(), lang: z.string().nullable() })),
  }),
  text: z.object({
    punctuation: z.boolean(),
    fillers: z.boolean(),
    stutterCollapse: z.boolean(),
    faNormalize: z.boolean(),
    faZwnj: z.boolean(),
    faPunctuation: z.boolean(),
    faDigits: z.boolean(),
    trailingSpace: z.boolean(),
  }),
  voiceCommands: z.object({ deleteSentence: z.array(z.string()), cancel: z.array(z.string()) }),
  dictionary: z.array(
    z.object({
      id: z.string(),
      from: z.string(),
      to: z.string(),
      lang: z.string().nullable(),
      caseSensitive: z.boolean(),
    }),
  ),
  insertion: z.object({
    method: insertMethod,
    restoreClipboard: z.boolean(),
    restoreDelayMs: z.number(),
    appRules: z.array(z.object({ exe: z.string(), method: insertMethod })),
  }),
  history: z.object({ retention: z.enum(["off", "days7", "days30", "forever"]) }),
  privacy: z.object({ updateChecks: z.boolean() }),
  advanced: z.object({ threads: z.number(), lowCpuOnBattery: z.boolean(), beam: z.number() }),
});

const catalogSchema: z.ZodType<Catalog> = z.object({
  schema: z.number(),
  catalogVersion: z.string(),
  source: z.object({ repo: z.string(), revision: z.string(), pathPrefix: z.string() }),
  artifacts: z.array(
    z.object({
      id: z.string(),
      kind: z.enum(["asr", "vad", "lid", "para"]),
      file: z.string(),
      langs: z.array(z.string()),
      gz: blob,
      raw: blob.nullable(),
      ramMiB: z.number(),
      wer: z.record(z.string(), z.number()),
      dedicated: z.boolean(),
      required: z.boolean(),
      license: z.string(),
    }),
  ),
  languages: z.array(
    z.object({ code: z.string(), name: z.string(), nativeName: z.string(), rtl: z.boolean() }),
  ),
  langAliases: z.record(z.string(), z.array(z.string())),
});

const range = z.object({ min: z.number(), max: z.number() });
const limitsSchema: z.ZodType<UiLimits> = z.object({
  holdThresholdMs: range,
  eouSilenceMs: range,
  lidConfidence: range,
  restoreDelayMs: range,
  threads: range,
  beam: range,
  maxLanguages: z.number(),
  dictionaryMaxEntries: z.number(),
  dictionaryFieldMaxChars: z.number(),
  appRulesMax: z.number(),
  voicePhrasesMax: z.number(),
  voicePhraseMaxChars: z.number(),
  historyPageMax: z.number(),
  maxUtteranceSecs: z.number(),
  keepAllMinRamBytes: z.number(),
});

/** Rust's default settings, exported by the app crate's tests. */
export const DEFAULT_SETTINGS_FIXTURE = settingsSchema.parse(defaultSettingsJson);
/** The catalog compiled into the app. */
export const CATALOG_FIXTURE = catalogSchema.parse(catalogJson);
/** The settings limits, exported by the app crate's tests. */
export const LIMITS_FIXTURE = limitsSchema.parse(uiLimitsJson);
