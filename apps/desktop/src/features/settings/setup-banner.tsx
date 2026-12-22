import { ArrowRightIcon } from "lucide-react";
import type { Route, SettingsPage } from "@/app/routes";
import { formatBytes } from "@/shared/lib/format";
import { useApp } from "@/shared/state/app-store";
import { installProgress } from "@/shared/state/model-progress";
import { Button } from "@/shared/ui/button";
import { Callout } from "@/shared/ui/callout";
import { Progress } from "@/shared/ui/progress";

/** Tells the user what is missing before they can dictate, wherever they are in settings. */
export const SetupBanner = ({
  page,
  navigate,
}: {
  page: SettingsPage;
  navigate: (r: Route) => void;
}) => {
  const { status, boot, plan, statuses, settings } = useApp();
  const progress = installProgress(boot.catalog, plan, statuses);
  if (status === "downloading") {
    return (
      <div className="flex flex-col gap-2 rounded-lg border bg-card px-4 py-3">
        <div className="flex items-center justify-between text-[13px]">
          <span className="font-medium">Downloading speech models…</span>
          <span className="text-muted-foreground tabular-nums">
            {formatBytes(progress.doneBytes)} / {formatBytes(progress.totalBytes)}
          </span>
        </div>
        <Progress
          value={progress.totalBytes === 0 ? null : progress.doneBytes / progress.totalBytes}
        />
      </div>
    );
  }
  if (status !== "needsModels" || page === "languages") {
    return null;
  }
  const noLanguages = settings.languages.selected.length === 0;
  return (
    <Callout
      tone="warning"
      title={
        noLanguages
          ? "Choose your languages to start dictating"
          : "Speech models are not downloaded yet"
      }
      action={
        <Button
          size="sm"
          variant="outline"
          onClick={() => {
            navigate({ name: "settings", page: "languages" });
          }}
        >
          Open Languages <ArrowRightIcon />
        </Button>
      }
    >
      {noLanguages
        ? "Saykey needs to know which languages you speak."
        : `${formatBytes(plan.downloadBytes)} to download, then everything runs offline.`}
    </Callout>
  );
};
