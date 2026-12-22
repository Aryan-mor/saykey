import { cn } from "@/shared/lib/cn";
import { desktopKeys } from "@/shared/lib/hotkey-label";
import { useInputStatus } from "@/shared/state/use-input-status";
import { KeyCombo } from "@/shared/ui/kbd";

/** The shortcut on desktops that keep it themselves: shown here, changed there. */
export const DesktopShortcut = ({ className }: { className?: string }) => {
  const status = useInputStatus();
  const label = status?.shortcutLabel ?? null;
  const error = status?.shortcutError ?? null;
  return (
    <div
      className={cn(
        "flex flex-col items-center gap-4 rounded-xl border bg-card px-6 py-7 text-center",
        className,
      )}
    >
      {label === null ? null : <KeyCombo keys={desktopKeys(label)} size="lg" />}
      <p className="max-w-md text-[13px] text-muted-foreground">
        {label === null
          ? "Your desktop has not set a shortcut for Saykey yet. Accept its dialog, or look for Saykey in its keyboard settings."
          : "Your desktop watches this shortcut for Saykey. Change it in the desktop's keyboard settings."}
      </p>
      {error === null ? null : (
        <p className="text-[13px] text-destructive" role="alert">
          The desktop reported: {error}
        </p>
      )}
    </div>
  );
};
