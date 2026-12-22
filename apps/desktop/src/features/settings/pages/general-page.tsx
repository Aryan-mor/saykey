import { MonitorIcon, MoonIcon, PanelBottomIcon, PanelTopIcon, SunIcon } from "lucide-react";
import { OS_NAMES } from "@/shared/lib/os-names";
import { useApp } from "@/shared/state/app-store";
import { PageHeader } from "@/shared/ui/page-header";
import { Segmented } from "@/shared/ui/segmented";
import { SettingRow, SettingsSection } from "@/shared/ui/settings-section";
import { Switch } from "@/shared/ui/switch";

/** Start-up, appearance and sounds. */
export const GeneralPage = () => {
  const { settings, patch, boot } = useApp();
  const names = OS_NAMES[boot.system.os];
  const g = settings.general;
  return (
    <>
      <PageHeader title="General" description="How Saykey starts and looks." />
      <SettingsSection title="Startup">
        <SettingRow
          label={names.autostart}
          description="Be ready to dictate as soon as you sign in."
          htmlFor="autostart"
        >
          <Switch
            id="autostart"
            checked={g.startWithWindows}
            onCheckedChange={(v) => {
              patch("general", { startWithWindows: v });
            }}
          />
        </SettingRow>
        <SettingRow
          label="Start in the tray"
          description={`Open quietly in the ${names.tray} instead of showing this window.`}
          htmlFor="hidden"
        >
          <Switch
            id="hidden"
            checked={g.launchHidden}
            onCheckedChange={(v) => {
              patch("general", { launchHidden: v });
            }}
          />
        </SettingRow>
      </SettingsSection>
      <SettingsSection title="Appearance">
        <SettingRow label="Theme">
          <Segmented
            ariaLabel="Theme"
            value={g.theme}
            onChange={(theme) => {
              patch("general", { theme });
            }}
            segments={[
              {
                value: "system",
                label: (
                  <>
                    <MonitorIcon /> System
                  </>
                ),
              },
              {
                value: "light",
                label: (
                  <>
                    <SunIcon /> Light
                  </>
                ),
              },
              {
                value: "dark",
                label: (
                  <>
                    <MoonIcon /> Dark
                  </>
                ),
              },
            ]}
          />
        </SettingRow>
        <SettingRow
          label="Dictation bar position"
          description="Where the live transcript appears while you speak."
        >
          <Segmented
            ariaLabel="Dictation bar position"
            value={g.hudPosition}
            onChange={(hudPosition) => {
              patch("general", { hudPosition });
            }}
            segments={[
              {
                value: "bottom",
                label: (
                  <>
                    <PanelBottomIcon /> Bottom
                  </>
                ),
              },
              {
                value: "top",
                label: (
                  <>
                    <PanelTopIcon /> Top
                  </>
                ),
              },
            ]}
          />
        </SettingRow>
        <SettingRow
          label="Sounds"
          description="A soft tone when recording starts and when text is inserted."
          htmlFor="sounds"
        >
          <Switch
            id="sounds"
            checked={g.sounds}
            onCheckedChange={(v) => {
              patch("general", { sounds: v });
            }}
          />
        </SettingRow>
      </SettingsSection>
    </>
  );
};
