import { KeyboardIcon } from "lucide-react";
import { useEffect, useState } from "react";
import type { HotkeyBinding } from "@/shared/ipc/generated/HotkeyBinding";
import { call, subscribe } from "@/shared/ipc/transport";
import { cn } from "@/shared/lib/cn";
import { bindingKeys } from "@/shared/lib/hotkey-label";
import { useApp } from "@/shared/state/app-store";
import { Button } from "@/shared/ui/button";
import { KeyCombo } from "@/shared/ui/kbd";
import { bindingProblem } from "./binding-rules";
import { DesktopShortcut } from "./desktop-shortcut";

/** The keys Saykey sees right now, so a key that never arrives is easy to spot. */
const HeldKeys = ({ held }: { held: HotkeyBinding | null }) => {
  const { os } = useApp().boot.system;
  const keys = held === null ? [] : bindingKeys(held, os);
  if (keys.length === 0) {
    return <p className="text-[12.5px] text-muted-foreground">Waiting for keys…</p>;
  }
  return <KeyCombo keys={keys} />;
};

const KeyRecorder = ({ className }: { className?: string }) => {
  const { settings, patch, boot } = useApp();
  const { os } = boot.system;
  const [recording, setRecording] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [held, setHeld] = useState<HotkeyBinding | null>(null);

  useEffect(() => {
    if (!recording) {
      return undefined;
    }
    const offHeld = subscribe("hotkey://held", setHeld);
    const off = subscribe("hotkey://recorded", (r) => {
      setRecording(false);
      if (r.kind === "cancelled") {
        return;
      }
      const issue = bindingProblem(r.binding, os);
      setProblem(issue);
      if (issue === null) {
        patch("hotkey", { binding: r.binding });
      }
    });
    return () => {
      off();
      offHeld();
      void call("recordHotkeyCancel");
    };
  }, [recording, patch, os]);

  const start = () => {
    setProblem(null);
    setHeld(null);
    setRecording(true);
    void call("recordHotkeyStart");
  };

  return (
    <div
      className={cn(
        "relative flex flex-col items-center gap-4 rounded-xl border bg-card px-6 py-7 text-center transition-[box-shadow,border-color]",
        recording && "border-primary shadow-[0_0_0_4px] shadow-primary/15",
        className,
      )}
    >
      {recording ? (
        <>
          <div className="grid size-11 animate-pulse place-items-center rounded-full bg-accent text-accent-foreground">
            <KeyboardIcon className="size-5" />
          </div>
          <div>
            <p className="font-medium">Press your new shortcut</p>
            <p className="mt-1 text-[13px] text-muted-foreground">
              Hold the keys together, then let go. Esc cancels.
            </p>
          </div>
          <HeldKeys held={held} />
          <Button
            variant="ghost"
            size="sm"
            onClick={() => {
              setRecording(false);
            }}
          >
            Cancel
          </Button>
        </>
      ) : (
        <>
          <KeyCombo keys={bindingKeys(settings.hotkey.binding, os)} size="lg" />
          <Button variant="outline" size="sm" onClick={start}>
            Change shortcut
          </Button>
        </>
      )}
      {problem === null ? null : (
        <p className="text-[13px] text-destructive" role="alert">
          {problem}
        </p>
      )}
    </div>
  );
};

/** Shows the hotkey big, and records a new one on request if Saykey is the one watching it. */
export const HotkeyRecorder = ({ className }: { className?: string }) => {
  const { desktopShortcut } = useApp().boot.system;
  return desktopShortcut ? (
    <DesktopShortcut className={className} />
  ) : (
    <KeyRecorder className={className} />
  );
};
