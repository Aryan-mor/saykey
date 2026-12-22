import { z } from "zod";
import type { DictionaryEntry } from "@/shared/ipc/generated/DictionaryEntry";

/** The dictionary entry form, limited by `maxChars`; duplicates of `others` are refused. */
export const entrySchema = (maxChars: number, others: readonly DictionaryEntry[]) =>
  z
    .object({
      from: z
        .string()
        .trim()
        .min(1, "Enter what you say")
        .max(maxChars, `At most ${maxChars} characters`),
      to: z
        .string()
        .trim()
        .min(1, "Enter what to write")
        .max(maxChars, `At most ${maxChars} characters`),
      lang: z.string().nullable(),
      caseSensitive: z.boolean(),
    })
    .refine(
      (e) =>
        !others.some((o) => o.from.toLowerCase() === e.from.toLowerCase() && o.lang === e.lang),
      { error: "There is already an entry for this", path: ["from"] },
    );
