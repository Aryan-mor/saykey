import { getCurrentWindow } from "@tauri-apps/api/window";
import { CopyIcon, MinusIcon, SquareIcon, XIcon, type LucideIcon } from "lucide-react";
import { cn } from "@/shared/lib/cn";
import { useWindowFrame } from "./use-window-frame";

interface ControlProps {
  icon: LucideIcon;
  label: string;
  onClick: () => void;
  className?: string;
}

const Control = ({ icon, label, onClick, className }: ControlProps) => {
  const Icon = icon;
  return (
    <button
      type="button"
      tabIndex={-1}
      aria-label={label}
      title={label}
      onClick={onClick}
      className={cn(
        "grid h-full flex-1 place-items-center text-muted-foreground transition-colors hover:bg-foreground/8 hover:text-foreground active:bg-foreground/12",
        className,
      )}
    >
      <Icon className="size-3.5" strokeWidth={1.75} />
    </button>
  );
};

/** Minimize, maximize and close, where the system draws no title bar. Above dialogs, so they always work. */
export const WindowControls = () => {
  const { frameless, maximized } = useWindowFrame();
  if (!frameless) {
    return null;
  }
  const appWindow = getCurrentWindow();
  return (
    <div
      data-window-chrome="controls"
      className="pointer-events-auto fixed top-0 right-0 z-60 flex h-(--title-bar-height) w-(--window-controls-width)"
    >
      <Control icon={MinusIcon} label="Minimize" onClick={() => void appWindow.minimize()} />
      <Control
        icon={maximized ? CopyIcon : SquareIcon}
        label={maximized ? "Restore" : "Maximize"}
        onClick={() => void appWindow.toggleMaximize()}
        className={maximized ? "[&_svg]:-scale-x-100" : "[&_svg]:size-3"}
      />
      <Control
        icon={XIcon}
        label="Close"
        onClick={() => void appWindow.close()}
        className="hover:bg-destructive hover:text-white active:bg-destructive/85"
      />
    </div>
  );
};
