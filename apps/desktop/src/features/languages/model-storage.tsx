import { FolderOpenIcon, Trash2Icon } from "lucide-react";
import { call } from "@/shared/ipc/transport";
import { formatBytes } from "@/shared/lib/format";
import { useApp } from "@/shared/state/app-store";
import { neededIds } from "@/shared/state/model-progress";
import { Badge } from "@/shared/ui/badge";
import { Button } from "@/shared/ui/button";
import { SettingRow, SettingsSection } from "@/shared/ui/settings-section";
import { languageName } from "./language-utils";

/** Installed model files, with a way to remove the ones no language uses. */
export const ModelStorage = () => {
  const { boot, plan, statuses, refreshStatuses } = useApp();
  const { catalog } = boot;
  const inUse = new Set(neededIds(catalog, plan));
  const installed = catalog.artifacts.filter((a) => statuses[a.id]?.kind === "installed");
  const total = installed.reduce((s, a) => s + (a.raw?.bytes ?? a.gz.bytes), 0);
  const remove = (id: string) => {
    void call("removeModel", { id }).then(refreshStatuses);
  };
  return (
    <SettingsSection
      title="Downloaded models"
      description={
        installed.length === 0 ? "Nothing downloaded yet." : `${formatBytes(total)} on disk`
      }
      action={
        <Button size="sm" variant="ghost" onClick={() => void call("openModelsDir")}>
          <FolderOpenIcon /> Open folder
        </Button>
      }
    >
      {installed.length === 0 ? (
        <p className="px-4 py-5 text-[13px] text-muted-foreground">
          Models appear here once downloaded.
        </p>
      ) : (
        installed.map((a) => (
          <SettingRow
            key={a.id}
            label={
              a.kind === "asr"
                ? a.langs.map((l) => languageName(catalog, l)).join(", ")
                : a.file.replace(/\.bin$/, "")
            }
            description={`${a.id} · ${formatBytes(a.raw?.bytes ?? a.gz.bytes)} · ${a.license}`}
          >
            {inUse.has(a.id) ? (
              <Badge tone="brand">In use</Badge>
            ) : (
              <Button
                size="sm"
                variant="ghost"
                onClick={() => {
                  remove(a.id);
                }}
              >
                <Trash2Icon /> Remove
              </Button>
            )}
          </SettingRow>
        ))
      )}
    </SettingsSection>
  );
};
