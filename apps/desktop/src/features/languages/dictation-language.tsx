import { XIcon } from "lucide-react";
import { useApp } from "@/shared/state/app-store";
import { Button } from "@/shared/ui/button";
import { Select } from "@/shared/ui/select";
import { SettingRow, SettingsSection } from "@/shared/ui/settings-section";
import { languageName } from "./language-utils";

const AUTO = "auto";

/** Auto-detect or a fixed language: the default, and the choices remembered per app. */
export const DictationLanguage = () => {
  const { settings, patch, boot } = useApp();
  const { selected, pinned, appLanguages } = settings.languages;
  const options = [
    { value: AUTO, label: "Auto-detect" },
    ...selected.map((code) => ({ value: code, label: languageName(boot.catalog, code) })),
  ];
  const toLang = (value: string) => (value === AUTO ? null : value);
  return (
    <SettingsSection
      title="Dictation language"
      description="While dictating, click the language in the floating bar to change it for that app."
    >
      <SettingRow label="Default" description="For apps where you haven’t chosen a language.">
        <Select
          ariaLabel="Default dictation language"
          value={pinned ?? AUTO}
          options={options}
          onChange={(value) => {
            patch("languages", { pinned: toLang(value) });
          }}
        />
      </SettingRow>
      {appLanguages.map(({ exe, lang }) => (
        <SettingRow key={exe} label={<span className="font-mono text-[13px]">{exe}</span>}>
          <Select
            ariaLabel={`Dictation language for ${exe}`}
            value={lang ?? AUTO}
            options={options}
            onChange={(value) => {
              patch("languages", {
                appLanguages: appLanguages.map((a) =>
                  a.exe === exe ? { exe, lang: toLang(value) } : a,
                ),
              });
            }}
          />
          <Button
            size="icon"
            variant="ghost"
            aria-label={`Use the default language for ${exe}`}
            onClick={() => {
              patch("languages", { appLanguages: appLanguages.filter((a) => a.exe !== exe) });
            }}
          >
            <XIcon />
          </Button>
        </SettingRow>
      ))}
    </SettingsSection>
  );
};
