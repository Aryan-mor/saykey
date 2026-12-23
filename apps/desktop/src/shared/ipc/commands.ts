import type { ArtifactStatus } from "./generated/ArtifactStatus";
import type { Bootstrap } from "./generated/Bootstrap";
import type { DeviceInfo } from "./generated/DeviceInfo";
import type { HistoryEntry } from "./generated/HistoryEntry";
import type { InputStatus } from "./generated/InputStatus";
import type { Plan } from "./generated/Plan";
import type { Settings } from "./generated/Settings";
import type { UpdateStatus } from "./generated/UpdateStatus";

/** Every command the Rust side exposes: its arguments and its result. */
export interface Commands {
  cancelInstall: { args: undefined; result: null };
  checkForUpdates: { args: undefined; result: null };
  computePlan: { args: { langs: string[]; preferQuality: boolean }; result: Plan };
  copyLast: { args: undefined; result: boolean };
  cycleLanguage: { args: undefined; result: null };
  getBootstrap: { args: undefined; result: Bootstrap };
  historyClear: { args: undefined; result: null };
  historyDelete: { args: { id: number }; result: null };
  historyList: {
    args: { query: string | null; limit: number; offset: number };
    result: HistoryEntry[];
  };
  hudCancel: { args: undefined; result: null };
  inputStatus: { args: undefined; result: InputStatus };
  installModels: { args: undefined; result: null };
  installUpdate: { args: undefined; result: null };
  lastTranscript: { args: undefined; result: string | null };
  listMicrophones: { args: undefined; result: DeviceInfo[] };
  micTestStart: { args: { deviceId: string | null }; result: null };
  micTestStop: { args: undefined; result: null };
  modelStatuses: { args: undefined; result: ArtifactStatus[] };
  openLogs: { args: undefined; result: null };
  openModelsDir: { args: undefined; result: null };
  openSettings: { args: { route: string | null }; result: null };
  openUrl: { args: { url: string }; result: null };
  quit: { args: undefined; result: null };
  recordHotkeyCancel: { args: undefined; result: null };
  recordHotkeyStart: { args: undefined; result: null };
  removeModel: { args: { id: string }; result: null };
  requestTyping: { args: undefined; result: null };
  saveSettings: { args: { settings: Settings }; result: Settings };
  setPractice: { args: { active: boolean }; result: null };
  updateStatus: { args: undefined; result: UpdateStatus };
  verifyModels: { args: undefined; result: string[] };
}

export type CommandName = keyof Commands;

/** The argument list of a command: none, or its argument object. */
export type CommandArgs<K extends CommandName> = Commands[K]["args"] extends undefined
  ? []
  : [Commands[K]["args"]];
