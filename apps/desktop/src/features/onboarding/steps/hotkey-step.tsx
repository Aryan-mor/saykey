import { HandIcon, MousePointerClickIcon } from "lucide-react";
import type { ReactNode } from "react";
import { HotkeyRecorder } from "@/features/hotkey/hotkey-recorder";
import { TypingAccess } from "@/features/input-access/typing-access";
import { useApp } from "@/shared/state/app-store";
import { useHotkeyKeys } from "@/shared/state/use-hotkey-keys";
import { Button } from "@/shared/ui/button";
import { Kbd, KeyCombo } from "@/shared/ui/kbd";
import { StepFrame } from "../step-frame";

const Way = ({
  icon,
  title,
  children,
}: {
  icon: ReactNode;
  title: string;
  children: ReactNode;
}) => (
  <div className="flex gap-3 rounded-xl border bg-card p-3.5 shadow-xs">
    <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-accent text-accent-foreground [&_svg]:size-4">
      {icon}
    </span>
    <div className="text-[13px] leading-relaxed">
      <p className="font-medium">{title}</p>
      <div className="text-muted-foreground">{children}</div>
    </div>
  </div>
);

/** Learn (or change) the hotkey. */
export const HotkeyStep = ({ onBack, onNext }: { onBack: () => void; onNext: () => void }) => {
  const { desktopShortcut } = useApp().boot.system;
  const keys = useHotkeyKeys();
  return (
    <StepFrame
      title="Your dictation shortcut"
      description="Hold it while you speak. Let go, and the text appears where your cursor is."
      footer={
        <>
          <Button variant="ghost" onClick={onBack}>
            Back
          </Button>
          <Button onClick={onNext}>Continue</Button>
        </>
      }
    >
      <TypingAccess />
      <HotkeyRecorder />
      <div className="grid gap-2.5 sm:grid-cols-2">
        <Way icon={<HandIcon />} title="Hold to talk">
          Hold <KeyCombo keys={keys} className="mx-0.5 align-middle" />, speak, release.
        </Way>
        <Way icon={<MousePointerClickIcon />} title="Tap for hands-free">
          Tap once to keep listening; tap again to finish.
          {desktopShortcut ? null : (
            <>
              {" "}
              <Kbd>Esc</Kbd> cancels.
            </>
          )}
        </Way>
      </div>
    </StepFrame>
  );
};
