import type { HotkeyBinding } from "@/shared/ipc/generated/HotkeyBinding";
import type { Os } from "@/shared/ipc/generated/Os";
import { OS_NAMES } from "./os-names";

const NAMED_KEYS: Readonly<Record<number, string>> = {
  0x08: "Backspace",
  0x09: "Tab",
  0x0d: "Enter",
  0x13: "Pause",
  0x14: "Caps Lock",
  0x20: "Space",
  0x21: "Page Up",
  0x22: "Page Down",
  0x23: "End",
  0x24: "Home",
  0x25: "←",
  0x26: "↑",
  0x27: "→",
  0x28: "↓",
  0x2d: "Insert",
  0x2e: "Delete",
  0xa5: "Right Alt",
  0xc0: "`",
  0xbd: "-",
  0xbb: "=",
  0xdb: "[",
  0xdd: "]",
  0xdc: "\\",
  0xba: ";",
  0xde: "'",
  0xbc: ",",
  0xbe: ".",
  0xbf: "/",
};

/** The label of a virtual-key code (`0x41` → `A`, `0x70` → `F1`). */
export const keyLabel = (vk: number): string => {
  const named = NAMED_KEYS[vk];
  if (named !== undefined) {
    return named;
  }
  if ((vk >= 0x30 && vk <= 0x39) || (vk >= 0x41 && vk <= 0x5a)) {
    return String.fromCodePoint(vk);
  }
  if (vk >= 0x70 && vk <= 0x87) {
    return `F${vk - 0x6f}`;
  }
  if (vk >= 0x60 && vk <= 0x69) {
    return `Num ${vk - 0x60}`;
  }
  return `Key ${vk.toString(16).toUpperCase()}`;
};

/** The keys of a chord in Windows order: Ctrl, Win, Alt, Shift, then the key. */
export const bindingKeys = (b: HotkeyBinding, os: Os): string[] => {
  const names = OS_NAMES[os].modifiers;
  const keys: string[] = [];
  if (b.ctrl) {
    keys.push(names.ctrl);
  }
  if (b.win) {
    keys.push(names.win);
  }
  if (b.alt) {
    keys.push(names.alt);
  }
  if (b.shift) {
    keys.push(names.shift);
  }
  if (b.key !== null) {
    keys.push(keyLabel(b.key));
  }
  return keys;
};

/** The keys in a desktop's own wording: `Press <Control><Super>space` or `Ctrl+Meta+Space`. */
export const desktopKeys = (label: string | null): string[] => {
  const keys = (label ?? "").split(/[\s<>+]+/).filter((k) => k !== "" && k !== "Press");
  return keys.length === 0 ? ["your shortcut"] : keys;
};
