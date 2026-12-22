import type { ArtifactState } from "@/shared/ipc/generated/ArtifactState";
import type { Catalog } from "@/shared/ipc/generated/Catalog";
import type { Plan } from "@/shared/ipc/generated/Plan";

/** Overall install progress for a set of artifacts. */
export interface InstallProgress {
  ids: string[];
  doneBytes: number;
  totalBytes: number;
  installed: number;
  failed: { id: string; message: string }[];
  active: boolean;
  complete: boolean;
}

/** The shared models and the plan's packs. */
export const neededIds = (catalog: Catalog, plan: Plan): string[] => [
  ...catalog.artifacts.filter((a) => a.required).map((a) => a.id),
  ...plan.packs,
];

const bytesDone = (state: ArtifactState | undefined, size: number): number => {
  switch (state?.kind) {
    case "installed":
    case "installing":
      return size;
    case "downloading":
      return state.done;
    case "failed":
    case "missing":
    case "queued":
    case undefined:
      return 0;
  }
};

/** Sums the progress of the plan's artifacts. */
export const installProgress = (
  catalog: Catalog,
  plan: Plan,
  statuses: Readonly<Record<string, ArtifactState>>,
): InstallProgress => {
  const ids = plan.packs.length === 0 ? [] : neededIds(catalog, plan);
  let doneBytes = 0;
  let totalBytes = 0;
  let installed = 0;
  let active = false;
  const failed: InstallProgress["failed"] = [];
  for (const id of ids) {
    const size = catalog.artifacts.find((a) => a.id === id)?.gz.bytes ?? 0;
    const state = statuses[id];
    totalBytes += size;
    doneBytes += bytesDone(state, size);
    if (state?.kind === "installed") {
      installed += 1;
    }
    if (state?.kind === "failed") {
      failed.push({ id, message: state.message });
    }
    if (state?.kind === "queued" || state?.kind === "downloading" || state?.kind === "installing") {
      active = true;
    }
  }
  return {
    ids,
    doneBytes,
    totalBytes,
    installed,
    failed,
    active,
    complete: ids.length > 0 && installed === ids.length,
  };
};
