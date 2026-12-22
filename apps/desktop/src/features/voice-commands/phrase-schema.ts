import { z } from "zod";

const SEPARATORS = /[,،;؛]/;

interface PhraseLimits {
  maxChars: number;
  /** How many more phrases the command can take. */
  room: number;
  /** Phrases already in use, by any command. */
  taken: readonly string[];
}

/** Letters and digits only: Saykey ignores case, spaces and punctuation when it listens for a phrase. */
const spoken = (phrase: string) => phrase.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");

/** The new phrases in one field, separated by commas; if one is refused, all are. */
export const phrasesSchema = ({ maxChars, room, taken }: PhraseLimits) =>
  z
    .string()
    .transform((text) =>
      text
        .split(SEPARATORS)
        .map((p) => p.trim())
        .filter((p) => spoken(p) !== ""),
    )
    .superRefine((phrases, ctx) => {
      const refuse = (message: string) => {
        ctx.addIssue({ code: "custom", message });
      };
      if (phrases.length === 0) {
        refuse("Enter what you say");
      }
      if (phrases.length > room) {
        refuse(`Only ${room} more can be added`);
      }
      const used = new Set(taken.map(spoken));
      for (const phrase of phrases) {
        if (phrase.length > maxChars) {
          refuse(`At most ${maxChars} characters per phrase`);
        }
        if (used.has(spoken(phrase))) {
          refuse(`“${phrase}” is already used`);
        }
        used.add(spoken(phrase));
      }
    });
