import type { AppStatus } from "./generated/AppStatus";
import type { ArtifactStatus } from "./generated/ArtifactStatus";
import type { HotkeyBinding } from "./generated/HotkeyBinding";
import type { HotkeyRecorded } from "./generated/HotkeyRecorded";
import type { HudMessage } from "./generated/HudMessage";
import type { Settings } from "./generated/Settings";
import type { UpdateStatus } from "./generated/UpdateStatus";

/** Every event the Rust side emits, by name, with its payload. */
export interface Events {
  "app://navigate": string;
  "app://status": AppStatus;
  "hotkey://held": HotkeyBinding;
  "hotkey://recorded": HotkeyRecorded;
  "hud://event": HudMessage;
  "hud://levels": number[];
  "mic://error": string;
  "mic://level": number;
  "models://status": ArtifactStatus;
  "practice://text": string;
  "settings://changed": Settings;
  "update://status": UpdateStatus;
}

export type EventName = keyof Events;
