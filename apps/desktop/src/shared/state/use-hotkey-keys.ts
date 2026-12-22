import { bindingKeys, desktopKeys } from "@/shared/lib/hotkey-label";
import { useApp } from "./app-store";
import { useInputStatus } from "./use-input-status";

/** The keys that start a dictation, as this system calls them. */
export const useHotkeyKeys = (): string[] => {
  const { settings, boot } = useApp();
  const status = useInputStatus();
  return boot.system.desktopShortcut
    ? desktopKeys(status?.shortcutLabel ?? null)
    : bindingKeys(settings.hotkey.binding, boot.system.os);
};
