import {
  CloudOffIcon,
  DownloadIcon,
  EyeOffIcon,
  FolderOpenIcon,
  HardDriveIcon,
} from "lucide-react";
import type { ReactNode } from "react";
import { call } from "@/shared/ipc/transport";
import { useApp } from "@/shared/state/app-store";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { PageHeader } from "@/shared/ui/page-header";
import { SettingRow, SettingsSection } from "@/shared/ui/settings-section";

const Pledge = ({
  icon,
  title,
  children,
}: {
  icon: ReactNode;
  title: string;
  children: ReactNode;
}) => (
  <div className="flex gap-3">
    <div className="grid size-9 shrink-0 place-items-center rounded-lg bg-accent text-accent-foreground [&_svg]:size-[18px]">
      {icon}
    </div>
    <div>
      <p className="text-sm font-medium">{title}</p>
      <p className="mt-0.5 text-[13px] leading-relaxed text-muted-foreground">{children}</p>
    </div>
  </div>
);

const Path = ({ label, path, onOpen }: { label: string; path: string; onOpen?: () => void }) => (
  <SettingRow
    label={label}
    description={<span className="selectable font-mono text-[12px] break-all">{path}</span>}
  >
    {onOpen === undefined ? null : (
      <Button size="sm" variant="outline" onClick={onOpen}>
        <FolderOpenIcon /> Open
      </Button>
    )}
  </SettingRow>
);

/** What stays on this computer, and where. */
export const PrivacyPage = () => {
  const { boot } = useApp();
  const source = boot.catalog.source;
  return (
    <>
      <PageHeader title="Privacy" description="Saykey is built to work without the internet." />
      <Card className="grid gap-5 p-5 sm:grid-cols-2">
        <Pledge icon={<CloudOffIcon />} title="Your voice never leaves this computer">
          Speech recognition, language detection and cleanup all run locally.
        </Pledge>
        <Pledge icon={<EyeOffIcon />} title="No accounts, no telemetry">
          Saykey does not collect usage data or crash reports.
        </Pledge>
        <Pledge icon={<DownloadIcon />} title="Network only for models">
          Model files come from {source.repo} on Hugging Face, pinned to one revision and checked by
          SHA-256.
        </Pledge>
        <Pledge icon={<HardDriveIcon />} title="Your history is yours">
          Transcripts are kept in a local file for as long as you choose, or not at all.
        </Pledge>
      </Card>
      <SettingsSection title="Where your data lives">
        <Path label="Settings and history" path={boot.app.dataDir} />
        <Path
          label="Speech models"
          path={boot.app.modelsDir}
          onOpen={() => void call("openModelsDir")}
        />
        <Path label="Logs" path={boot.app.logsDir} onOpen={() => void call("openLogs")} />
      </SettingsSection>
    </>
  );
};
