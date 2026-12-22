import {
  createContext,
  use,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import type { AppStatus } from "@/shared/ipc/generated/AppStatus";
import type { ArtifactState } from "@/shared/ipc/generated/ArtifactState";
import type { ArtifactStatus } from "@/shared/ipc/generated/ArtifactStatus";
import type { Bootstrap } from "@/shared/ipc/generated/Bootstrap";
import type { Plan } from "@/shared/ipc/generated/Plan";
import type { Settings } from "@/shared/ipc/generated/Settings";
import { call, subscribe } from "@/shared/ipc/transport";

/** Settings keys whose value is an object section (not the dictionary list or a flag). */
export type SettingsSection = {
  [K in keyof Settings]: Settings[K] extends unknown[]
    ? never
    : Settings[K] extends object
      ? K
      : never;
}[keyof Settings];

interface AppContextValue {
  boot: Bootstrap;
  settings: Settings;
  plan: Plan;
  statuses: Readonly<Record<string, ArtifactState>>;
  status: AppStatus;
  /** Replaces the settings (optimistically) and saves them. */
  update: (recipe: (current: Settings) => Settings) => void;
  /** Merges `value` into one settings section and saves. */
  patch: <K extends SettingsSection>(key: K, value: Partial<Settings[K]>) => void;
  refreshStatuses: () => void;
  saveError: string | null;
}

const AppContext = createContext<AppContextValue | null>(null);

const toMap = (list: ArtifactStatus[]): Record<string, ArtifactState> =>
  Object.fromEntries(list.map((s) => [s.id, s.state]));

const useSavedSettings = (initial: Settings) => {
  const [settings, setSettings] = useState(initial);
  const [saveError, setSaveError] = useState<string | null>(null);
  const latest = useRef(initial);
  const seq = useRef(0);
  const pending = useRef(0);

  const update = useCallback((recipe: (current: Settings) => Settings) => {
    const next = recipe(latest.current);
    latest.current = next;
    setSettings(next);
    seq.current += 1;
    const mine = seq.current;
    pending.current += 1;
    call("saveSettings", { settings: next })
      .then((saved) => {
        if (mine === seq.current) {
          latest.current = saved;
          setSettings(saved);
          setSaveError(null);
        }
      })
      .catch((e: unknown) => {
        setSaveError(String(e));
      })
      .finally(() => {
        pending.current -= 1;
      });
  }, []);

  const patch = useCallback(
    <K extends SettingsSection>(key: K, value: Partial<Settings[K]>) => {
      update((current) => {
        const next = { ...current };
        next[key] = { ...current[key], ...value };
        return next;
      });
    },
    [update],
  );

  /** Changes made elsewhere (tray, hotkey); while our own saves are in flight, their echoes are stale. */
  const replaceFromBackend = useCallback((s: Settings) => {
    if (pending.current > 0) {
      return;
    }
    latest.current = s;
    setSettings(s);
  }, []);

  return { settings, update, patch, saveError, replaceFromBackend };
};

const useTheme = (theme: Settings["general"]["theme"]) => {
  // Before the first paint: otherwise the light theme shows for a moment.
  useLayoutEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const dark = theme === "dark" || (theme === "system" && media.matches);
      document.documentElement.classList.toggle("dark", dark);
    };
    apply();
    media.addEventListener("change", apply);
    return () => {
      media.removeEventListener("change", apply);
    };
  }, [theme]);
};

const AppStateProvider = ({ boot, children }: { boot: Bootstrap; children: ReactNode }) => {
  const { settings, update, patch, saveError, replaceFromBackend } = useSavedSettings(
    boot.settings,
  );
  const [plan, setPlan] = useState(boot.plan);
  const [statuses, setStatuses] = useState(() => toMap(boot.statuses));
  const [status, setStatus] = useState(boot.status);
  useTheme(settings.general.theme);

  const refreshStatuses = useCallback(() => {
    void call("modelStatuses").then((list) => {
      setStatuses(toMap(list));
    });
  }, []);

  useEffect(() => {
    const offs = [
      subscribe("models://status", (s) => {
        setStatuses((prev) => ({ ...prev, [s.id]: s.state }));
      }),
      subscribe("app://status", (s) => {
        setStatus(s);
        refreshStatuses();
      }),
      subscribe("settings://changed", replaceFromBackend),
    ];
    return () => {
      offs.forEach((off) => {
        off();
      });
    };
  }, [refreshStatuses, replaceFromBackend]);

  const { selected, preferQuality } = settings.languages;
  useEffect(() => {
    let current = true;
    void call("computePlan", { langs: selected, preferQuality }).then((p) => {
      if (current) {
        setPlan(p);
      }
    });
    return () => {
      current = false;
    };
  }, [selected, preferQuality]);

  const value = useMemo(
    () => ({ boot, settings, plan, statuses, status, update, patch, refreshStatuses, saveError }),
    [boot, settings, plan, statuses, status, update, patch, refreshStatuses, saveError],
  );
  return <AppContext value={value}>{children}</AppContext>;
};

/** Loads the start-up data, then provides app state to `children`. */
export const AppProvider = ({
  children,
  fallback,
}: {
  children: ReactNode;
  fallback: ReactNode;
}) => {
  const [boot, setBoot] = useState<Bootstrap | null>(null);
  useEffect(() => {
    void call("getBootstrap").then(setBoot);
  }, []);
  if (boot === null) {
    return fallback;
  }
  return <AppStateProvider boot={boot}>{children}</AppStateProvider>;
};

/** The app state; only inside `AppProvider`. */
export const useApp = (): AppContextValue => {
  const value = use(AppContext);
  if (value === null) {
    throw new Error("useApp outside AppProvider");
  }
  return value;
};
