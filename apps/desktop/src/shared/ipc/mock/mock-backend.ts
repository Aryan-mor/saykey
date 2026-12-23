import { z } from "zod";
import type { CommandArgs, CommandName, Commands } from "../commands";
import type { EventName, Events } from "../events";
import type { AppStatus } from "../generated/AppStatus";
import type { ArtifactState } from "../generated/ArtifactState";
import type { ArtifactStatus } from "../generated/ArtifactStatus";
import type { HistoryEntry } from "../generated/HistoryEntry";
import type { HotkeyBinding } from "../generated/HotkeyBinding";
import type { Settings } from "../generated/Settings";
import type { SystemHints } from "../generated/SystemHints";
import { emit, on } from "./emitter";
import {
  CATALOG_FIXTURE,
  DEFAULT_SETTINGS_FIXTURE,
  LIMITS_FIXTURE,
  settingsSchema,
} from "./fixtures";
import { startHudDemo } from "./hud-demo";
import { mockSelect } from "./mock-plan";

const STORAGE_KEY = "sayra.preview.settings";
const DOWNLOAD_TICK_MS = 120;
const DOWNLOAD_STEP = 0.07;

const loadSettings = (): Settings => {
  const stored = window.localStorage.getItem(STORAGE_KEY);
  const parsed = stored === null ? undefined : settingsSchema.safeParse(JSON.parse(stored));
  return parsed?.success === true ? parsed.data : DEFAULT_SETTINGS_FIXTURE;
};

interface MockState {
  settings: Settings;
  installed: Set<string>;
  installing: boolean;
  last: string | null;
  micTimer: number;
  practice: boolean;
  typingAllowed: boolean;
  history: HistoryEntry[];
}

const state: MockState = {
  settings: loadSettings(),
  installed: new Set(),
  installing: false,
  last: null,
  micTimer: 0,
  practice: false,
  typingAllowed: false,
  history: [],
};

const osSchema = z.enum(["windows", "macos", "linux"]).catch("windows");

/** `?os=macos`, `linux` or `wayland` previews the app as it is there; the default is Windows. */
const mockSystem = (): SystemHints => {
  const preview = new URLSearchParams(window.location.search).get("os");
  const wayland = preview === "wayland";
  const os = wayland ? "linux" : osSchema.parse(preview);
  return {
    os,
    asksForTyping: os === "macos" || wayland,
    desktopShortcut: wayland,
    mouseChord: os !== "linux",
    suggested: ["en", "fa"],
    ramBytes: 16 * 1024 ** 3,
    cpuThreads: 12,
  };
};

const plan = () =>
  mockSelect(
    CATALOG_FIXTURE,
    state.settings.languages.selected,
    state.settings.languages.preferQuality,
  );

const needed = (): string[] => [
  ...CATALOG_FIXTURE.artifacts.filter((a) => a.required).map((a) => a.id),
  ...plan().packs,
];

const modelsReady = () =>
  plan().packs.length > 0 && needed().every((id) => state.installed.has(id));

const appStatus = (): AppStatus => {
  if (state.installing) {
    return "downloading";
  }
  if (!modelsReady()) {
    return "needsModels";
  }
  return state.settings.hotkey.paused ? "paused" : "ready";
};

const statusOf = (id: string): ArtifactStatus => ({
  id,
  state: { kind: state.installed.has(id) ? "installed" : "missing" },
});

const setStatus = (id: string, s: ArtifactState) => {
  emit("models://status", { id, state: s });
};

const downloadOne = (id: string, total: number): Promise<void> =>
  new Promise((resolve) => {
    let done = 0;
    const timer = window.setInterval(() => {
      done = Math.min(total, done + total * DOWNLOAD_STEP * (0.6 + Math.random()));
      setStatus(id, { kind: "downloading", done: Math.round(done), total });
      if (done >= total) {
        window.clearInterval(timer);
        setStatus(id, { kind: "installing" });
        window.setTimeout(() => {
          state.installed.add(id);
          setStatus(id, { kind: "installed" });
          resolve();
        }, 400);
      }
    }, DOWNLOAD_TICK_MS);
  });

const install = async () => {
  if (state.installing) {
    return;
  }
  state.installing = true;
  emit("app://status", appStatus());
  const missing = needed().filter((id) => !state.installed.has(id));
  missing.forEach((id) => {
    setStatus(id, { kind: "queued" });
  });
  for (const id of missing) {
    const bytes = CATALOG_FIXTURE.artifacts.find((a) => a.id === id)?.gz.bytes ?? 1;
    await downloadOne(id, bytes);
  }
  state.installing = false;
  emit("app://status", appStatus());
};

const SAMPLE_HISTORY: [string, string, string | null, number][] = [
  ["Thanks for the update. I'll review the draft this afternoon.", "en", "outlook.exe", 4200],
  ["سلام، جلسه فردا ساعت ده برگزار می‌شود.", "fa", "telegram.exe", 3100],
  ["Können wir den Termin auf Donnerstag verschieben?", "de", "slack.exe", 2800],
  ["Add a test for the empty selection case.", "en", "code.exe", 2300],
];

const seedHistory = (): HistoryEntry[] =>
  SAMPLE_HISTORY.map(([text, lang, app, durationMs], i) => ({
    id: i + 1,
    createdAt: Date.now() - (i + 1) * 47 * 60_000,
    text,
    lang,
    app,
    durationMs,
  }));
state.history = seedHistory();

const MODIFIERS: Record<string, keyof Omit<HotkeyBinding, "key">> = {
  Alt: "alt",
  Control: "ctrl",
  Meta: "win",
  Shift: "shift",
};

const recordChord = () => {
  const binding: HotkeyBinding = { ctrl: false, win: false, alt: false, shift: false, key: null };
  const down = (e: KeyboardEvent) => {
    e.preventDefault();
    const modifier = MODIFIERS[e.key];
    if (e.key === "Escape" && !binding.ctrl && !binding.alt && !binding.shift && !binding.win) {
      emit("hotkey://recorded", { kind: "cancelled" });
      stop();
      return;
    }
    if (modifier) {
      binding[modifier] = true;
    } else {
      binding.key = e.key.length === 1 ? (e.key.toUpperCase().codePointAt(0) ?? null) : null;
    }
    emit("hotkey://held", { ...binding });
  };
  const up = (e: KeyboardEvent) => {
    e.preventDefault();
    emit("hotkey://recorded", { kind: "binding", binding: { ...binding } });
    stop();
  };
  const stop = () => {
    window.removeEventListener("keydown", down, true);
    window.removeEventListener("keyup", up, true);
  };
  window.addEventListener("keydown", down, true);
  window.addEventListener("keyup", up, true);
};

const startMicTest = () => {
  window.clearInterval(state.micTimer);
  let t = 0;
  state.micTimer = window.setInterval(() => {
    t += 1;
    const speaking = Math.sin(t / 9) > -0.2;
    emit("mic://level", speaking ? 0.35 + Math.random() * 0.5 : Math.random() * 0.06);
  }, 50);
};

const PRACTICE_SAMPLE = "This is Sayra, typing what I say.";

/** Ctrl+Shift+Space in the browser preview stands in for a dictation into the practice box. */
window.addEventListener("keydown", (e) => {
  if (state.practice && e.ctrlKey && e.shiftKey && e.code === "Space") {
    e.preventDefault();
    state.last = PRACTICE_SAMPLE;
    emit("practice://text", PRACTICE_SAMPLE);
  }
});

type Handlers = {
  [K in CommandName]: (
    ...args: CommandArgs<K>
  ) => Commands[K]["result"] | Promise<Commands[K]["result"]>;
};

const handlers: Handlers = {
  cancelInstall: () => null,
  checkForUpdates: () => {
    emit("update://status", { kind: "upToDate" });
    return null;
  },
  computePlan: ({ langs, preferQuality }) => mockSelect(CATALOG_FIXTURE, langs, preferQuality),
  copyLast: () => state.last !== null,
  cycleLanguage: () => null,
  getBootstrap: () => ({
    settings: state.settings,
    catalog: CATALOG_FIXTURE,
    plan: plan(),
    statuses: CATALOG_FIXTURE.artifacts.map((a) => statusOf(a.id)),
    status: appStatus(),
    app: {
      version: "0.1.0",
      commit: "preview",
      repository: "https://github.com/Aryan-mor/sayra",
      dataDir: "%APPDATA%\\Sayra",
      modelsDir: "%LOCALAPPDATA%\\Sayra\\models",
      logsDir: "%LOCALAPPDATA%\\app.sayra.desktop\\logs",
    },
    system: mockSystem(),
    limits: LIMITS_FIXTURE,
    autostart: state.settings.general.startWithWindows,
  }),
  historyClear: () => {
    state.history = [];
    return null;
  },
  historyDelete: ({ id }) => {
    state.history = state.history.filter((h) => h.id !== id);
    return null;
  },
  historyList: ({ query, limit, offset }) => {
    const q = query?.toLowerCase();
    const rows =
      q === undefined
        ? state.history
        : state.history.filter((h) => h.text.toLowerCase().includes(q));
    return rows.slice(offset, offset + limit);
  },
  hudCancel: () => null,
  inputStatus: () => ({
    typingMissing: mockSystem().asksForTyping && !state.typingAllowed,
    shortcutLabel: "Press <Control><Super>space",
    shortcutError: null,
  }),
  installModels: () => {
    void install();
    return null;
  },
  installUpdate: () => null,
  lastTranscript: () => state.last,
  listMicrophones: () => [
    { id: "mic-array", name: "Microphone Array (Realtek Audio)", isDefault: true },
    { id: "usb-headset", name: "Headset Microphone (USB Audio)", isDefault: false },
  ],
  micTestStart: () => {
    startMicTest();
    return null;
  },
  micTestStop: () => {
    window.clearInterval(state.micTimer);
    return null;
  },
  modelStatuses: () => CATALOG_FIXTURE.artifacts.map((a) => statusOf(a.id)),
  openLogs: () => null,
  openModelsDir: () => null,
  openSettings: () => null,
  openUrl: ({ url }) => {
    window.open(url, "_blank", "noopener");
    return null;
  },
  quit: () => null,
  recordHotkeyCancel: () => null,
  recordHotkeyStart: () => {
    recordChord();
    return null;
  },
  removeModel: ({ id }) => {
    state.installed.delete(id);
    return null;
  },
  requestTyping: () => {
    state.typingAllowed = true;
    return null;
  },
  saveSettings: ({ settings }) => {
    state.settings = settings;
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
    emit("settings://changed", settings);
    emit("app://status", appStatus());
    return settings;
  },
  setPractice: ({ active }) => {
    state.practice = active;
    return null;
  },
  updateStatus: () => ({ kind: "idle" }),
  verifyModels: () => [],
};

/** Answers a command in the browser preview. */
export const mockCall = <K extends CommandName>(
  name: K,
  args: CommandArgs<K>,
): Promise<Commands[K]["result"]> => {
  const handler: Handlers[K] = handlers[name];
  return Promise.resolve(handler(...args));
};

let stopDemo: (() => void) | undefined;

/** Subscribes to a mock event; the HUD's first subscription starts the demo with `?demo`. */
export const mockSubscribe = <K extends EventName>(
  name: K,
  handler: (payload: Events[K]) => void,
): (() => void) => {
  const off = on(name, handler);
  if (
    name === "hud://event" &&
    stopDemo === undefined &&
    new URLSearchParams(window.location.search).has("demo")
  ) {
    stopDemo = startHudDemo();
  }
  return off;
};
