import { CheckIcon, DownloadIcon, PackageIcon, XIcon } from "lucide-react";
import type { ArtifactState } from "@/shared/ipc/generated/ArtifactState";
import type { Plan } from "@/shared/ipc/generated/Plan";
import { call } from "@/shared/ipc/transport";
import { formatBytes } from "@/shared/lib/format";
import { useApp } from "@/shared/state/app-store";
import { installProgress } from "@/shared/state/model-progress";
import { Badge } from "@/shared/ui/badge";
import { Button } from "@/shared/ui/button";
import { Callout } from "@/shared/ui/callout";
import { Card } from "@/shared/ui/card";
import { Progress } from "@/shared/ui/progress";
import { languageName } from "./language-utils";

const StateBadge = ({ state }: { state: ArtifactState | undefined }) => {
  switch (state?.kind) {
    case "installed":
      return (
        <Badge tone="success">
          <CheckIcon /> Ready
        </Badge>
      );
    case "downloading":
      return (
        <Badge tone="brand">{Math.round((state.done / Math.max(1, state.total)) * 100)}%</Badge>
      );
    case "installing":
      return <Badge tone="brand">Unpacking…</Badge>;
    case "queued":
      return <Badge>Waiting</Badge>;
    case "failed":
      return <Badge tone="danger">Failed</Badge>;
    case "missing":
    case undefined:
      return <Badge>Not downloaded</Badge>;
  }
};

const Row = ({
  title,
  detail,
  bytes,
  state,
}: {
  title: string;
  detail: string;
  bytes: number;
  state: ArtifactState | undefined;
}) => (
  <div className="flex items-center gap-3 px-4 py-3">
    <div className="grid size-8 shrink-0 place-items-center rounded-lg bg-muted text-muted-foreground">
      <PackageIcon className="size-4" />
    </div>
    <div className="flex min-w-0 flex-1 flex-col gap-1">
      <div className="flex items-center justify-between gap-3">
        <span className="truncate text-sm font-medium">{title}</span>
        <StateBadge state={state} />
      </div>
      <span className="truncate text-[12px] text-muted-foreground">
        {detail} · {formatBytes(bytes)}
      </span>
      {state?.kind === "downloading" ? (
        <Progress value={state.done / Math.max(1, state.total)} className="mt-1 h-1" />
      ) : null}
    </div>
  </div>
);

const DownloadAction = ({ downloading }: { downloading: boolean }) =>
  downloading ? (
    <Button size="sm" variant="ghost" onClick={() => void call("cancelInstall")}>
      <XIcon /> Cancel
    </Button>
  ) : (
    <Button size="sm" onClick={() => void call("installModels")}>
      <DownloadIcon /> Download
    </Button>
  );

interface PlanCardProps {
  plan: Plan;
  /** Hide the download controls (onboarding has its own). */
  readOnly?: boolean;
}

/** The models a language selection needs, their download state and the totals. */
export const PlanCard = ({ plan, readOnly = false }: PlanCardProps) => {
  const { boot, statuses, status } = useApp();
  const { catalog } = boot;
  const progress = installProgress(catalog, plan, statuses);
  const shared = catalog.artifacts.filter((a) => a.required);
  const sharedBytes = shared.reduce((s, a) => s + a.gz.bytes, 0);
  const sharedState = shared.every((a) => statuses[a.id]?.kind === "installed")
    ? statuses[shared[0]?.id ?? ""]
    : shared.map((a) => statuses[a.id]).find((s) => s?.kind !== "installed");
  const downloading = status === "downloading" || progress.active;
  const remaining = progress.totalBytes - progress.doneBytes;

  if (plan.packs.length === 0) {
    return null;
  }
  return (
    <Card className="overflow-hidden">
      <div className="divide-y">
        {plan.packs.map((id) => {
          const artifact = catalog.artifacts.find((a) => a.id === id);
          const langs = plan.routing.sessions[id] ?? [];
          const covers = artifact?.langs.length ?? 0;
          return (
            <Row
              key={id}
              title={langs.map((l) => languageName(catalog, l)).join(" + ")}
              detail={covers > 1 ? `${covers}-language model` : "Dedicated model"}
              bytes={artifact?.gz.bytes ?? 0}
              state={statuses[id]}
            />
          );
        })}
        <Row
          title="Voice detection, language ID and punctuation"
          detail="Shared by every language"
          bytes={sharedBytes}
          state={sharedState}
        />
      </div>
      <div className="flex items-center justify-between gap-4 border-t bg-muted/40 px-4 py-3">
        <p className="text-[12.5px] text-muted-foreground">
          {progress.complete ? (
            <>
              Everything is downloaded · about {Math.round(plan.ramMiB)} MB of memory while loaded
            </>
          ) : (
            <>
              <span className="font-medium text-foreground">{formatBytes(remaining)}</span> to
              download · about {Math.round(plan.ramMiB)} MB of memory
            </>
          )}
        </p>
        {readOnly || progress.complete ? null : <DownloadAction downloading={downloading} />}
      </div>
      {progress.failed.length > 0 ? (
        <div className="border-t p-3">
          <Callout
            tone="danger"
            title="Download failed"
            action={
              readOnly ? undefined : (
                <Button size="sm" variant="outline" onClick={() => void call("installModels")}>
                  Retry
                </Button>
              )
            }
          >
            {progress.failed[0]?.message}
          </Callout>
        </div>
      ) : null}
    </Card>
  );
};

/** Warns about languages no model covers. */
export const MissingLanguages = ({ plan }: { plan: Plan }) => {
  const { boot } = useApp();
  if (plan.missing.length === 0) {
    return null;
  }
  return (
    <Callout tone="warning" title="Not available yet">
      No speech model covers {plan.missing.map((l) => languageName(boot.catalog, l)).join(", ")}.
    </Callout>
  );
};
