import { CheckCircle2Icon } from "lucide-react";
import { formatBytes } from "@/shared/lib/format";
import { useApp } from "@/shared/state/app-store";
import { installProgress } from "@/shared/state/model-progress";
import { Progress } from "@/shared/ui/progress";

/** The model download, kept visible through the remaining steps. */
export const DownloadStrip = () => {
  const { boot, plan, statuses } = useApp();
  const p = installProgress(boot.catalog, plan, statuses);
  if (p.ids.length === 0 || (!p.active && !p.complete && p.failed.length === 0)) {
    return null;
  }
  if (p.complete) {
    return (
      <p className="flex items-center gap-1.5 text-[12.5px] text-success">
        <CheckCircle2Icon className="size-3.5" /> Speech models ready
      </p>
    );
  }
  if (p.failed.length > 0) {
    return (
      <p className="text-[12.5px] text-destructive">Download failed: {p.failed[0]?.message}</p>
    );
  }
  return (
    <div className="flex w-56 flex-col gap-1.5">
      <div className="flex justify-between text-[11.5px] text-muted-foreground tabular-nums">
        <span>Downloading models</span>
        <span>
          {formatBytes(p.doneBytes)} / {formatBytes(p.totalBytes)}
        </span>
      </div>
      <Progress value={p.totalBytes === 0 ? null : p.doneBytes / p.totalBytes} />
    </div>
  );
};
