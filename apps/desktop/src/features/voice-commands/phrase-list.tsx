import { PlusIcon, XIcon } from "lucide-react";
import { useId, useState } from "react";
import type { VoiceCommands } from "@/shared/ipc/generated/VoiceCommands";
import { useApp } from "@/shared/state/app-store";
import { Badge } from "@/shared/ui/badge";
import { Button } from "@/shared/ui/button";
import { Input } from "@/shared/ui/input";
import { phrasesSchema } from "./phrase-schema";

interface PhraseListProps {
  command: keyof VoiceCommands;
  label: string;
  description: string;
  placeholder: string;
}

/** One spoken command: the phrases that trigger it and a field to add more. */
export const PhraseList = ({ command, label, description, placeholder }: PhraseListProps) => {
  const { settings, patch, boot } = useApp();
  const id = useId();
  const [draft, setDraft] = useState("");
  const [error, setError] = useState<string | null>(null);
  const phrases = settings.voiceCommands[command];
  const room = boot.limits.voicePhrasesMax - phrases.length;
  const full = room <= 0;

  const add = () => {
    const parsed = phrasesSchema({
      maxChars: boot.limits.voicePhraseMaxChars,
      room,
      taken: Object.values(settings.voiceCommands).flat(),
    }).safeParse(draft);
    if (!parsed.success) {
      setError(parsed.error.issues[0]?.message ?? null);
      return;
    }
    patch("voiceCommands", { [command]: [...phrases, ...parsed.data] });
    setDraft("");
  };

  const remove = (phrase: string) => {
    patch("voiceCommands", { [command]: phrases.filter((p) => p !== phrase) });
  };

  return (
    <div className="flex flex-col gap-2.5 px-4 py-3">
      <div className="flex flex-col gap-0.5">
        <label htmlFor={id} className="text-sm font-medium">
          {label}
        </label>
        <p className="text-[12.5px] leading-snug text-muted-foreground">{description}</p>
      </div>
      {phrases.length === 0 ? (
        <Badge tone="warning" className="self-start">
          Off until you add a phrase
        </Badge>
      ) : (
        <ul className="flex flex-wrap gap-1.5">
          {phrases.map((phrase) => (
            <li key={phrase}>
              <Badge tone="brand" className="text-[12.5px]">
                <bdi>{phrase}</bdi>
                <button
                  type="button"
                  aria-label={`Remove “${phrase}”`}
                  className="rounded-full p-0.5 outline-none hover:bg-foreground/10 focus-visible:ring-[3px] focus-visible:ring-ring/50"
                  onClick={() => {
                    remove(phrase);
                  }}
                >
                  <XIcon />
                </button>
              </Badge>
            </li>
          ))}
        </ul>
      )}
      <form
        className="flex gap-2"
        onSubmit={(e) => {
          e.preventDefault();
          add();
        }}
      >
        <Input
          id={id}
          dir="auto"
          value={draft}
          disabled={full}
          placeholder={placeholder}
          aria-invalid={error !== null}
          aria-describedby={error === null ? undefined : `${id}-error`}
          onChange={(e) => {
            setDraft(e.target.value);
            setError(null);
          }}
        />
        <Button type="submit" variant="outline" disabled={full}>
          <PlusIcon /> Add
        </Button>
      </form>
      {error === null ? null : (
        <p id={`${id}-error`} className="text-xs text-destructive">
          {error}
        </p>
      )}
    </div>
  );
};
