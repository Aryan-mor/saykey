import type { HudEvent } from "../generated/HudEvent";
import { emit } from "./emitter";

interface Step {
  at: number;
  event: HudEvent;
  ttlMs?: number;
}

const PREVIEW = "Let's meet tomorrow at ten and go over the draft";
const words = PREVIEW.split(" ");

const englishSteps = (): Step[] => {
  const steps: Step[] = [
    { at: 0, event: { kind: "listening", lang: null, pinned: false, rtl: false } },
  ];
  words.forEach((_, i) => {
    const committed = words.slice(0, Math.max(0, i - 1)).join(" ");
    const open = words.slice(Math.max(0, i - 1), i + 1).join(" ");
    steps.push({
      at: 500 + i * 260,
      event: { kind: "preview", committed, open, tail: "", lang: "en", rtl: false },
    });
    if (i === 3) {
      steps.push({
        at: 520 + i * 260,
        event: { kind: "language", lang: "en", switched: false, rtl: false },
      });
    }
  });
  const end = 500 + words.length * 260;
  steps.push({ at: end + 200, event: { kind: "processing" } });
  steps.push({ at: end + 600, event: { kind: "inserted", text: `${PREVIEW}.` }, ttlMs: 700 });
  return steps;
};

const persianSteps = (offset: number): Step[] => [
  { at: offset, event: { kind: "listening", lang: "fa", pinned: true, rtl: true } },
  {
    at: offset + 700,
    event: {
      kind: "preview",
      committed: "سلام، امروز",
      open: "می‌خواهم",
      tail: "",
      lang: "fa",
      rtl: true,
    },
  },
  {
    at: offset + 1400,
    event: {
      kind: "preview",
      committed: "سلام، امروز می‌خواهم",
      open: "گزارش را بفرستم",
      tail: "",
      lang: "fa",
      rtl: true,
    },
  },
  { at: offset + 2300, event: { kind: "copied", reason: "elevated" }, ttlMs: 2500 },
];

const LEVEL_EVERY_MS = 33;
const CYCLE_MS = 12_000;

/** Plays a scripted dictation in the HUD (browser preview with `?demo`). */
export const startHudDemo = (): (() => void) => {
  const timers: number[] = [];
  const run = () => {
    for (const s of [...englishSteps(), ...persianSteps(6500)]) {
      timers.push(
        window.setTimeout(() => {
          emit("hud://event", { event: s.event, ttlMs: s.ttlMs ?? null });
        }, s.at),
      );
    }
  };
  run();
  const cycle = window.setInterval(run, CYCLE_MS);
  let phase = 0;
  const levels = window.setInterval(() => {
    phase += 1;
    const bars = Array.from({ length: 3 }, (_, i) =>
      Math.max(
        0,
        0.45 +
          0.4 * Math.sin((phase + i) / 2.3) * Math.sin(phase / 7) +
          (Math.random() - 0.5) * 0.25,
      ),
    );
    emit("hud://levels", bars);
  }, LEVEL_EVERY_MS);
  return () => {
    timers.forEach((t) => {
      window.clearTimeout(t);
    });
    window.clearInterval(cycle);
    window.clearInterval(levels);
  };
};
