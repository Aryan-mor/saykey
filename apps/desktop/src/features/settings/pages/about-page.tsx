import { ExternalLinkIcon } from "lucide-react";
import { call } from "@/shared/ipc/transport";
import { useApp } from "@/shared/state/app-store";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { Logo } from "@/shared/ui/logo";
import { SettingRow, SettingsSection } from "@/shared/ui/settings-section";

const CREDITS = [
  { name: "TinyASR, tinylid, tinypar", by: "Telegram", license: "GPL-3.0-or-later" },
  { name: "Silero VAD", by: "Silero Team", license: "MIT" },
  { name: "Tauri", by: "The Tauri Programme", license: "MIT / Apache-2.0" },
  { name: "Radix UI, Lucide, Tailwind CSS", by: "Their authors", license: "MIT / ISC" },
  { name: "Vazirmatn font", by: "Saber Rastikerdar", license: "OFL-1.1" },
] as const;

const open = (url: string) => {
  void call("openUrl", { url });
};

/** Version, licence and credits. */
export const AboutPage = () => {
  const { boot } = useApp();
  const { app, catalog } = boot;
  const modelsUrl = `https://huggingface.co/${catalog.source.repo}`;
  return (
    <>
      <Card className="flex items-center gap-5 p-6">
        <Logo className="size-16 drop-shadow-md" />
        <div className="flex flex-1 flex-col gap-1">
          <h1 className="font-display text-2xl font-semibold">Saykey</h1>
          <p className="text-[13px] text-muted-foreground">Local, multilingual voice dictation.</p>
          <p className="selectable text-xs text-muted-foreground tabular-nums">
            Version {app.version} · {app.commit}
          </p>
        </div>
        <Button
          variant="outline"
          onClick={() => {
            open(`${app.repository}/releases`);
          }}
        >
          Check for updates <ExternalLinkIcon />
        </Button>
      </Card>
      <SettingsSection title="Project">
        <SettingRow
          label="Source code"
          description="Saykey is free software under the GNU GPL, version 3 or later."
        >
          <Button
            size="sm"
            variant="outline"
            onClick={() => {
              open(app.repository);
            }}
          >
            GitHub <ExternalLinkIcon />
          </Button>
        </SettingRow>
        <SettingRow label="Licence" description="You may use, study, share and change it.">
          <Button
            size="sm"
            variant="outline"
            onClick={() => {
              open("https://www.gnu.org/licenses/gpl-3.0.html");
            }}
          >
            GPL-3.0 <ExternalLinkIcon />
          </Button>
        </SettingRow>
        <SettingRow
          label="Speech models"
          description={`Catalog ${catalog.catalogVersion} · revision ${catalog.source.revision.slice(0, 10)}`}
        >
          <Button
            size="sm"
            variant="outline"
            onClick={() => {
              open(modelsUrl);
            }}
          >
            Hugging Face <ExternalLinkIcon />
          </Button>
        </SettingRow>
      </SettingsSection>
      <SettingsSection title="Built with">
        {CREDITS.map((c) => (
          <SettingRow key={c.name} label={c.name} description={c.by}>
            <span className="text-xs text-muted-foreground">{c.license}</span>
          </SettingRow>
        ))}
      </SettingsSection>
    </>
  );
};
