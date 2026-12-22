import type { Os } from "@/shared/ipc/generated/Os";
import { call } from "@/shared/ipc/transport";
import { useApp } from "@/shared/state/app-store";
import { useInputStatus } from "@/shared/state/use-input-status";
import { Button } from "@/shared/ui/button";
import { Callout } from "@/shared/ui/callout";

const HOW: Record<Os, string> = {
  windows: "",
  macos:
    "macOS needs your OK before Saykey can notice the shortcut and type for you. Turn Saykey on in System Settings → Privacy & Security → Accessibility.",
  linux:
    "Your desktop needs your OK before Saykey can type for you. It calls this remote control or remote interaction. Until then, Saykey copies the text and you paste it.",
};

/** Asks for the permission to type into other apps, where the system wants one and it is missing. */
export const TypingAccess = () => {
  const { os } = useApp().boot.system;
  const status = useInputStatus();
  if (status?.typingMissing !== true) {
    return null;
  }
  return (
    <Callout title="Let Saykey type into other apps">
      <p>{HOW[os]}</p>
      <Button
        size="sm"
        className="mt-3"
        onClick={() => {
          void call("requestTyping");
        }}
      >
        Allow typing
      </Button>
    </Callout>
  );
};
