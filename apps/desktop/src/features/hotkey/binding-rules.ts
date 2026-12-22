import type { HotkeyBinding } from "@/shared/ipc/generated/HotkeyBinding";

const VK_RMENU = 0xa5;
const VK_F13 = 0x7c;
const VK_F24 = 0x87;

/** Shortcuts people use all day; taking them over would break normal typing. */
const RESERVED: { ctrl: boolean; win: boolean; alt: boolean; shift: boolean; key: number }[] = [
  ..."ACVXZYSFPWTNO"
    .split("")
    .map((c) => ({ ctrl: true, win: false, alt: false, shift: false, key: c.charCodeAt(0) })),
  { ctrl: false, win: true, alt: false, shift: false, key: 0x4c },
  { ctrl: false, win: true, alt: false, shift: false, key: 0x44 },
  { ctrl: false, win: true, alt: false, shift: false, key: 0x56 },
  { ctrl: false, win: false, alt: true, shift: false, key: 0x09 },
  { ctrl: false, win: false, alt: true, shift: false, key: 0x73 },
];

/** Why a chord cannot be the hotkey, or `null` if it can. */
export const bindingProblem = (b: HotkeyBinding): string | null => {
  const modifiers = [b.ctrl, b.win, b.alt, b.shift].filter(Boolean).length;
  const standalone = b.key === VK_RMENU || (b.key !== null && b.key >= VK_F13 && b.key <= VK_F24);
  if (modifiers === 0 && !standalone) {
    return "Use at least one of Ctrl, Win or Alt. A single key would fire while you type.";
  }
  if (modifiers === 1 && b.shift && b.key !== null) {
    return "Shift plus a key types a capital letter. Add Ctrl, Win or Alt.";
  }
  const reserved = RESERVED.some(
    (r) =>
      r.ctrl === b.ctrl &&
      r.win === b.win &&
      r.alt === b.alt &&
      r.shift === b.shift &&
      r.key === b.key,
  );
  if (reserved) {
    return "That shortcut is used by Windows or most apps. Pick another one.";
  }
  return null;
};
