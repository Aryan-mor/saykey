import { HandIcon, LockIcon, RepeatIcon } from "lucide-react";
import type { ReactNode } from "react";
import { useState } from "react";
import { TypingAccess } from "@/features/input-access/typing-access";
import type { HotkeyMode } from "@/shared/ipc/generated/HotkeyMode";
import { cn } from "@/shared/lib/cn";
import { useApp } from "@/shared/state/app-store";
import { useHotkeyKeys } from "@/shared/state/use-hotkey-keys";
import { Kbd, KeyCombo } from "@/shared/ui/kbd";
import { PageHeader } from "@/shared/ui/page-header";
import { SettingRow, SettingsSection } from "@/shared/ui/settings-section";
import { Slider } from "@/shared/ui/slider";
import { Switch } from "@/shared/ui/switch";
import { HotkeyRecorder } from "./hotkey-recorder";

const MODES: { value: HotkeyMode; title: string; body: string; icon: ReactNode }[] = [
  {
    value: "holdAndTap",
    title: "Hold or tap",
    body: "Hold to talk. Tap once to keep listening hands-free.",
    icon: <HandIcon />,
  },
  {
    value: "holdOnly",
    title: "Hold only",
    body: "Recording lasts exactly as long as you hold the keys.",
    icon: <LockIcon />,
  },
  {
    value: "toggleOnly",
    title: "Tap to toggle",
    body: "Tap to start, tap again to finish.",
    icon: <RepeatIcon />,
  },
];

const ModePicker = () => {
  const { settings, patch } = useApp();
  return (
    <div role="radiogroup" aria-label="Recording mode" className="grid gap-2.5 sm:grid-cols-3">
      {MODES.map((m) => {
        const checked = settings.hotkey.mode === m.value;
        return (
          <button
            key={m.value}
            type="button"
            role="radio"
            aria-checked={checked}
            onClick={() => {
              patch("hotkey", { mode: m.value });
            }}
            className={cn(
              "flex flex-col items-start gap-1.5 rounded-xl border bg-card p-3.5 text-start shadow-xs transition-[border-color,box-shadow] outline-none hover:border-ring/50 focus-visible:ring-[3px] focus-visible:ring-ring/40 [&_svg]:size-4",
              checked && "border-primary ring-1 ring-primary",
            )}
          >
            <span className={cn("text-muted-foreground", checked && "text-accent-foreground")}>
              {m.icon}
            </span>
            <span className="text-sm font-medium">{m.title}</span>
            <span className="text-[12.5px] leading-snug text-muted-foreground">{m.body}</span>
          </button>
        );
      })}
    </div>
  );
};

const Shortcut = ({ keys, children }: { keys: ReactNode; children: ReactNode }) => (
  <div className="flex items-center justify-between gap-4 px-4 py-2.5 text-[13px]">
    <span className="text-muted-foreground">{children}</span>
    {keys}
  </div>
);

/** The dictation shortcut and how it behaves. */
export const HotkeyPage = () => {
  const { settings, patch, boot } = useApp();
  const hk = settings.hotkey;
  const [hold, setHold] = useState(hk.holdThresholdMs);
  const [silence, setSilence] = useState(hk.eouSilenceMs);
  const lim = boot.limits;
  const keys = useHotkeyKeys();
  const { desktopShortcut, mouseChord } = boot.system;
  return (
    <>
      <PageHeader title="Hotkey" description="The shortcut you hold while speaking." />
      <TypingAccess />
      <HotkeyRecorder />
      <SettingsSection title="Recording mode">
        <div className="p-3">
          <ModePicker />
        </div>
        <SettingRow
          label="Hold time"
          description="A press shorter than this counts as a tap."
          disabled={hk.mode !== "holdAndTap" && !hk.mouseChord}
        >
          <Slider
            ariaLabel="Hold time"
            value={hold}
            min={lim.holdThresholdMs.min}
            max={lim.holdThresholdMs.max}
            step={10}
            onChange={setHold}
            onCommit={(v) => {
              patch("hotkey", { holdThresholdMs: v });
            }}
          />
          <span className="w-14 text-end text-[13px] text-muted-foreground tabular-nums">
            {hold} ms
          </span>
        </SettingRow>
        {mouseChord ? (
          <SettingRow
            label="Hold left + right mouse buttons"
            description="Press both together over a text field to talk, and let go to finish. Right-clicks respond slightly later while this is on."
            htmlFor="mouse-chord"
          >
            <Switch
              id="mouse-chord"
              checked={hk.mouseChord}
              onCheckedChange={(v) => {
                patch("hotkey", { mouseChord: v });
              }}
            />
          </SettingRow>
        ) : null}
        <SettingRow
          label="Pause hotkey"
          description="Ignore the shortcut until you turn this off."
          htmlFor="paused"
        >
          <Switch
            id="paused"
            checked={hk.paused}
            onCheckedChange={(v) => {
              patch("hotkey", { paused: v });
            }}
          />
        </SettingRow>
      </SettingsSection>
      <SettingsSection title="Hands-free">
        <SettingRow
          label="Stop when I stop talking"
          description="Finishes hands-free dictation after a pause."
          htmlFor="eou"
        >
          <Switch
            id="eou"
            checked={hk.eouAutoStop}
            onCheckedChange={(v) => {
              patch("hotkey", { eouAutoStop: v });
            }}
          />
        </SettingRow>
        <SettingRow label="Pause length" disabled={!hk.eouAutoStop}>
          <Slider
            ariaLabel="Pause length"
            value={silence}
            min={lim.eouSilenceMs.min}
            max={lim.eouSilenceMs.max}
            step={100}
            onChange={setSilence}
            onCommit={(v) => {
              patch("hotkey", { eouSilenceMs: v });
            }}
          />
          <span className="w-14 text-end text-[13px] text-muted-foreground tabular-nums">
            {(silence / 1000).toFixed(1)} s
          </span>
        </SettingRow>
      </SettingsSection>
      <SettingsSection title="While recording">
        <div className="divide-y">
          {desktopShortcut ? null : <Shortcut keys={<Kbd>Esc</Kbd>}>Cancel and discard</Shortcut>}
          {hk.mode === "holdAndTap" && !desktopShortcut ? (
            <Shortcut keys={<KeyCombo keys={[...keys, "Space"]} />}>
              Keep listening hands-free
            </Shortcut>
          ) : null}
          {desktopShortcut ? null : (
            <Shortcut keys={<KeyCombo keys={[...keys, "Shift"]} />}>
              Switch language (Auto → each language)
            </Shortcut>
          )}
          <Shortcut keys={<KeyCombo keys={keys} />}>
            {hk.mode === "holdOnly" ? "Release to finish" : "Tap again to finish hands-free"}
          </Shortcut>
        </div>
      </SettingsSection>
    </>
  );
};
