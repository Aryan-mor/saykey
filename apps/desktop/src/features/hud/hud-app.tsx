import {
  AlertCircleIcon,
  CheckIcon,
  ClipboardCheckIcon,
  EarIcon,
  LockIcon,
  PinIcon,
  XIcon,
} from "lucide-react";
import { useEffect, useReducer, useRef, useState } from "react";
import { call, subscribe } from "@/shared/ipc/transport";
import { cn } from "@/shared/lib/cn";
import { Spinner } from "@/shared/ui/spinner";
import { HIDDEN_VIEW, reduceHud, type HudFinal, type HudView } from "./hud-state";
import { playCue } from "./sounds";
import { Waveform } from "./waveform";

const BARS = 9;
const FADE_MS = 180;

const FINAL_ICONS = {
  check: CheckIcon,
  clipboard: ClipboardCheckIcon,
  x: XIcon,
  ear: EarIcon,
  alert: AlertCircleIcon,
} as const;

const TONES: Record<HudFinal["tone"], string> = {
  success: "bg-emerald-400/15 text-emerald-300",
  info: "bg-sky-400/15 text-sky-300",
  muted: "bg-white/10 text-white/70",
  danger: "bg-rose-400/15 text-rose-300",
};

const useLevels = () => {
  const [levels, setLevels] = useState<number[]>(() => Array.from({ length: BARS }, () => 0));
  useEffect(
    () =>
      subscribe("hud://levels", (batch) => {
        setLevels((prev) => [...prev, ...batch].slice(-BARS));
      }),
    [],
  );
  return levels;
};

const useSoundsSetting = () => {
  const [sounds, setSounds] = useState(false);
  useEffect(() => {
    void call("getBootstrap").then((b) => {
      setSounds(b.settings.general.sounds);
    });
    return subscribe("settings://changed", (s) => {
      setSounds(s.general.sounds);
    });
  }, []);
  return sounds;
};

const useHud = () => {
  const [view, dispatch] = useReducer(reduceHud, HIDDEN_VIEW);
  const sounds = useSoundsSetting();
  const soundsRef = useRef(sounds);
  useEffect(() => {
    soundsRef.current = sounds;
  }, [sounds]);
  useEffect(
    () =>
      subscribe("hud://event", (msg) => {
        dispatch(msg);
        if (!soundsRef.current) {
          return;
        }
        if (msg.event.kind === "listening") {
          playCue("start");
        } else if (msg.event.kind === "inserted") {
          playCue("done");
        } else if (msg.event.kind === "error") {
          playCue("error");
        }
      }),
    [],
  );
  return view;
};

/** True from `ttlMs - FADE_MS` after a final state, so the pill fades before the window hides. */
const useLeaving = (view: HudView) => {
  const [leavingStamp, setLeavingStamp] = useState(-1);
  useEffect(() => {
    if (view.phase !== "final" || view.ttlMs === null) {
      return undefined;
    }
    const stamp = view.stamp;
    const timer = window.setTimeout(
      () => {
        setLeavingStamp(stamp);
      },
      Math.max(0, view.ttlMs - FADE_MS),
    );
    return () => {
      window.clearTimeout(timer);
    };
  }, [view.phase, view.ttlMs, view.stamp]);
  return leavingStamp === view.stamp || !view.visible;
};

const chipLabel = (view: HudView) => {
  if (view.lang === null) {
    return "auto";
  }
  return view.pinned ? view.lang : `auto · ${view.lang}`;
};

const LangChip = ({ view }: { view: HudView }) => (
  <button
    key={view.switches}
    type="button"
    disabled={view.phase !== "live"}
    aria-label={`Language: ${chipLabel(view)}. Change for this app`}
    title="Change language for this app"
    onClick={() => void call("cycleLanguage")}
    className={cn(
      "inline-flex h-6 shrink-0 items-center gap-1 rounded-full bg-white/10 px-2 text-[11px] font-semibold tracking-wide text-white/85 uppercase transition-colors enabled:hover:bg-white/20",
      view.switches > 0 && "animate-in zoom-in-75 duration-300 bg-candy-pink/25 text-candy-pink",
      view.lang === null && "text-white/60",
    )}
  >
    {view.pinned ? <PinIcon className="size-3" /> : null}
    {chipLabel(view)}
  </button>
);

const LiveText = ({ view }: { view: HudView }) => {
  const empty = view.committed === "" && view.open === "" && view.tail === "";
  if (empty) {
    return (
      <span className="text-white/55">
        {view.phase === "processing" ? "Finishing…" : "Listening… speak now"}
      </span>
    );
  }
  return (
    <span className="whitespace-pre">
      <span className="text-white">{view.committed}</span>
      {view.open === "" ? null : <span className="text-white/70"> {view.open}</span>}
      {view.tail === "" ? null : <span className="text-white/40"> {view.tail}</span>}
    </span>
  );
};

const Live = ({ view, levels }: { view: HudView; levels: number[] }) => (
  <>
    <div className="grid w-12 shrink-0 place-items-center">
      {view.phase === "processing" ? (
        <Spinner className="size-5 text-candy-pink" />
      ) : (
        <Waveform levels={levels} />
      )}
    </div>
    <div
      dir={view.rtl ? "rtl" : "ltr"}
      lang={view.lang ?? undefined}
      className={cn(
        "flex min-w-0 flex-1 justify-end overflow-hidden text-[14.5px] leading-none",
        view.rtl
          ? "[mask-image:linear-gradient(to_left,transparent,black_18%)]"
          : "[mask-image:linear-gradient(to_right,transparent,black_18%)]",
      )}
    >
      <LiveText view={view} />
    </div>
    <div className="flex shrink-0 items-center gap-1.5">
      {view.locked ? <LockIcon className="size-3.5 text-white/60" aria-label="Hands-free" /> : null}
      <LangChip view={view} />
      <button
        type="button"
        aria-label="Cancel"
        onClick={() => void call("hudCancel")}
        className="grid size-7 place-items-center rounded-full text-white/55 transition-colors hover:bg-white/10 hover:text-white"
      >
        <XIcon className="size-4" />
      </button>
    </div>
  </>
);

const Final = ({ final }: { final: HudFinal }) => {
  const Icon = FINAL_ICONS[final.icon];
  return (
    <div className="flex min-w-0 flex-1 items-center gap-3 animate-in fade-in-0 duration-150">
      <span
        className={cn("grid size-8 shrink-0 place-items-center rounded-full", TONES[final.tone])}
      >
        <Icon className="size-4" strokeWidth={2.5} />
      </span>
      <div className="flex min-w-0 flex-col gap-0.5">
        <span className="truncate text-[13.5px] font-medium text-white">{final.title}</span>
        {final.detail === null ? null : (
          <span className="truncate text-[12px] text-white/55" dir="auto">
            {final.detail}
          </span>
        )}
      </div>
    </div>
  );
};

/** The floating dictation bar: live waveform, transcript preview, language and result. */
export const HudApp = () => {
  const view = useHud();
  const levels = useLevels();
  const leaving = useLeaving(view);
  return (
    <div className="flex h-screen w-screen items-center justify-center p-3">
      <div
        role="status"
        aria-live="polite"
        className={cn(
          "flex h-14 w-full items-center gap-3 rounded-full bg-zinc-900/92 ps-3 pe-2.5 text-white shadow-[0_10px_30px_-6px_rgba(0,0,0,0.55)] ring-1 ring-white/10 backdrop-blur-xl transition-[opacity,transform] duration-200",
          leaving ? "scale-[0.97] opacity-0" : "scale-100 opacity-100",
        )}
      >
        {view.phase === "final" && view.final !== null ? (
          <Final final={view.final} />
        ) : (
          <Live view={view} levels={levels} />
        )}
      </div>
    </div>
  );
};
