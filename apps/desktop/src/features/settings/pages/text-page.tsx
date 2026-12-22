import { VoiceCommandsSection } from "@/features/voice-commands/voice-commands-section";
import type { TextSettings } from "@/shared/ipc/generated/TextSettings";
import { useApp } from "@/shared/state/app-store";
import { Callout } from "@/shared/ui/callout";
import { PageHeader } from "@/shared/ui/page-header";
import { SettingRow, SettingsSection } from "@/shared/ui/settings-section";
import { Switch } from "@/shared/ui/switch";

interface ToggleSpec {
  key: keyof TextSettings;
  label: string;
  description: string;
  example?: [string, string];
}

const GENERAL: ToggleSpec[] = [
  {
    key: "punctuation",
    label: "Automatic punctuation",
    description: "Adds periods, commas and capitals from the whole sentence.",
  },
  {
    key: "fillers",
    label: "Remove filler words",
    description: "Drops “um”, “uh”, “äh”, “اِم” and similar.",
    example: ["um so I think we're ready", "So I think we're ready"],
  },
  {
    key: "stutterCollapse",
    label: "Collapse repeated words",
    description: "Turns “I I I think” into “I think”.",
  },
  {
    key: "trailingSpace",
    label: "Add a space after the text",
    description: "So the next dictation does not run into this one.",
  },
];

const PERSIAN: ToggleSpec[] = [
  {
    key: "faNormalize",
    label: "Normalize Persian letters",
    description: "Arabic ي and ك become Persian ی and ک.",
    example: ["كتاب ي", "کتاب ی"],
  },
  {
    key: "faZwnj",
    label: "Half-spaces (ZWNJ)",
    description: "Joins prefixes and suffixes with a zero-width non-joiner.",
    example: ["می روم", "می‌روم"],
  },
  {
    key: "faPunctuation",
    label: "Persian punctuation",
    description: "Uses ، ؛ ؟ instead of , ; ?",
  },
  { key: "faDigits", label: "Persian digits", description: "Writes ۱۲۳ instead of 123." },
];

const Toggles = ({ specs, disabled }: { specs: ToggleSpec[]; disabled?: boolean }) => {
  const { settings, patch } = useApp();
  return specs.map((s) => (
    <SettingRow
      key={s.key}
      label={s.label}
      htmlFor={s.key}
      disabled={disabled}
      description={
        <>
          {s.description}
          {s.example === undefined ? null : (
            <span className="mt-1 flex items-center gap-1.5 text-[12px]">
              <span className="rounded bg-muted px-1.5 py-0.5 text-muted-foreground line-through decoration-muted-foreground/40">
                {s.example[0]}
              </span>
              →
              <span className="rounded bg-accent px-1.5 py-0.5 text-accent-foreground">
                {s.example[1]}
              </span>
            </span>
          )}
        </>
      }
    >
      <Switch
        id={s.key}
        disabled={disabled}
        checked={settings.text[s.key]}
        onCheckedChange={(v) => {
          patch("text", { [s.key]: v });
        }}
      />
    </SettingRow>
  ));
};

/** Punctuation, cleanup and Persian text rules. */
export const TextPage = () => {
  const { settings } = useApp();
  const persian = settings.languages.selected.includes("fa");
  return (
    <>
      <PageHeader
        title="Text & cleanup"
        description="What Saykey does to the words before they are inserted."
      />
      <SettingsSection title="Formatting">
        <Toggles specs={GENERAL} />
      </SettingsSection>
      <VoiceCommandsSection />
      <SettingsSection
        title="Persian (فارسی)"
        description="Applied only to text recognized as Persian."
      >
        <Toggles specs={PERSIAN} disabled={!persian} />
      </SettingsSection>
      {persian ? null : <Callout>Add Persian on the Languages page to use these rules.</Callout>}
    </>
  );
};
