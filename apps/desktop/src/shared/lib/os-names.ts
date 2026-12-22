import type { Os } from "@/shared/ipc/generated/Os";

/** What each system calls the things Saykey talks about. */
interface OsNames {
  modifiers: { ctrl: string; win: string; alt: string; shift: string };
  autostart: string;
  /** Where the Saykey icon is. */
  tray: string;
  microphoneAccess: string;
  programExample: string;
}

export const OS_NAMES: Record<Os, OsNames> = {
  windows: {
    modifiers: { ctrl: "Ctrl", win: "Win", alt: "Alt", shift: "Shift" },
    autostart: "Start with Windows",
    tray: "notification area",
    microphoneAccess: "Windows Settings → Privacy & security → Microphone",
    programExample: "notepad.exe",
  },
  macos: {
    modifiers: { ctrl: "⌃ Control", win: "⌘ Command", alt: "⌥ Option", shift: "⇧ Shift" },
    autostart: "Open at login",
    tray: "menu bar",
    microphoneAccess: "System Settings → Privacy & Security → Microphone",
    programExample: "TextEdit",
  },
  linux: {
    modifiers: { ctrl: "Ctrl", win: "Super", alt: "Alt", shift: "Shift" },
    autostart: "Start when I log in",
    tray: "system tray",
    microphoneAccess: "your desktop's sound settings",
    programExample: "gedit",
  },
};
