import { formatBytes } from "@/shared/lib/format";
import { useApp } from "@/shared/state/app-store";
import { PageHeader } from "@/shared/ui/page-header";
import { Segmented } from "@/shared/ui/segmented";
import { SettingRow, SettingsSection } from "@/shared/ui/settings-section";
import { Switch } from "@/shared/ui/switch";
import { DictationLanguage } from "./dictation-language";
import { LanguagePicker } from "./language-picker";
import { ModelStorage } from "./model-storage";
import { MissingLanguages, PlanCard } from "./plan-card";

/** The user's languages, the models they need, and memory use. */
export const LanguagesPage = () => {
  const { settings, patch, plan, boot } = useApp();
  const lang = settings.languages;
  const lowRam = boot.system.ramBytes < boot.limits.keepAllMinRamBytes;
  return (
    <>
      <PageHeader
        title="Languages & models"
        description="Speak any of your languages. Saykey detects which one and switches by itself."
      />
      <SettingsSection title="Your languages">
        <div className="p-4">
          <LanguagePicker
            value={lang.selected}
            suggested={boot.system.suggested}
            onChange={(selected) => {
              patch("languages", {
                selected,
                pinned: lang.pinned !== null && selected.includes(lang.pinned) ? lang.pinned : null,
              });
            }}
          />
        </div>
      </SettingsSection>
      <DictationLanguage />
      <MissingLanguages plan={plan} />
      <section className="flex flex-col gap-2.5">
        <h2 className="px-1 text-[13px] font-semibold">Models for these languages</h2>
        {plan.packs.length === 0 ? (
          <p className="px-1 text-[13px] text-muted-foreground">
            Add a language to see what to download.
          </p>
        ) : (
          <PlanCard plan={plan} />
        )}
      </section>
      <SettingsSection title="Options">
        <SettingRow
          label="Prefer accuracy over download size"
          description="Uses a dedicated model per language where one exists."
          htmlFor="quality"
        >
          <Switch
            id="quality"
            checked={lang.preferQuality}
            onCheckedChange={(v) => {
              patch("languages", { preferQuality: v });
            }}
          />
        </SettingRow>
        <SettingRow
          label="Memory"
          description={
            lang.residency === "keepAll"
              ? "All models stay loaded, the fastest switching between languages."
              : `Models load when needed and unload after idling.${lowRam ? ` Recommended below ${formatBytes(boot.limits.keepAllMinRamBytes)} of RAM.` : ""}`
          }
        >
          <Segmented
            ariaLabel="Memory"
            value={lang.residency}
            onChange={(residency) => {
              patch("languages", { residency });
            }}
            segments={[
              { value: "keepAll", label: "Keep loaded" },
              { value: "lowMemory", label: "Save memory" },
            ]}
          />
        </SettingRow>
      </SettingsSection>
      <ModelStorage />
    </>
  );
};
