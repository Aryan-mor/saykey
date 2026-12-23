import { DownloadIcon, ExternalLinkIcon, RefreshCwIcon } from "lucide-react";
import { useState } from "react";
import { call } from "@/shared/ipc/transport";
import { useApp } from "@/shared/state/app-store";
import { Button } from "@/shared/ui/button";
import { updateMessage } from "./update-label";
import { useUpdateStatus } from "./use-update-status";

/** The one update button that fits the moment, with what it is about. */
export const UpdateAction = () => {
  const { boot, settings } = useApp();
  const status = useUpdateStatus();
  const [error, setError] = useState<string | null>(null);
  const message =
    error ??
    updateMessage(status, { os: boot.system.os, updatesOn: settings.privacy.updateChecks });

  const install = () => {
    setError(null);
    void call("installUpdate").catch((e: unknown) => {
      setError(String(e));
    });
  };

  const button = () => {
    if (status.kind === "ready") {
      return (
        <Button onClick={install}>
          Restart and update <DownloadIcon />
        </Button>
      );
    }
    if (status.kind === "available") {
      return (
        <Button
          onClick={() => {
            void call("openUrl", { url: `${boot.app.repository}/releases/latest` });
          }}
        >
          Download <ExternalLinkIcon />
        </Button>
      );
    }
    return (
      <Button
        variant="outline"
        disabled={status.kind === "checking" || status.kind === "downloading"}
        onClick={() => {
          setError(null);
          void call("checkForUpdates");
        }}
      >
        Check for updates <RefreshCwIcon />
      </Button>
    );
  };

  return (
    <div className="flex max-w-64 flex-col items-end gap-1.5">
      {button()}
      <p role="status" className="text-right text-xs text-muted-foreground">
        {message}
      </p>
    </div>
  );
};
