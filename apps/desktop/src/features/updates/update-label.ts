import type { Os } from "@/shared/ipc/generated/Os";
import type { UpdateStatus } from "@/shared/ipc/generated/UpdateStatus";

interface Context {
  os: Os;
  /** The "Update automatically" setting. */
  updatesOn: boolean;
}

const readyMessage = (version: string, automatic: boolean, { os, updatesOn }: Context): string => {
  if (automatic && updatesOn) {
    return `Sayra ${version} installs when you close this window.`;
  }
  const ready = `Sayra ${version} is ready.`;
  return os === "macos" ? `${ready} macOS may ask for typing access again.` : ready;
};

/** The line that says where the updater stands; `null` when there is nothing to say. */
export const updateMessage = (status: UpdateStatus, context: Context): string | null => {
  switch (status.kind) {
    case "idle": {
      return null;
    }
    case "checking": {
      return "Checking for updates…";
    }
    case "upToDate": {
      return "Sayra is up to date.";
    }
    case "downloading": {
      return `Downloading Sayra ${status.version}…`;
    }
    case "ready": {
      return readyMessage(status.version, status.automatic, context);
    }
    case "available": {
      return `Sayra ${status.version} is available.`;
    }
    case "failed": {
      return `Update failed: ${status.message}`;
    }
  }
};
