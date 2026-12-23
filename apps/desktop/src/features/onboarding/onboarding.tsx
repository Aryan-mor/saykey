import { getCurrentWindow } from "@tauri-apps/api/window";
import { useState } from "react";
import type { Route } from "@/app/routes";
import { isTauri } from "@/shared/ipc/transport";
import { useApp } from "@/shared/state/app-store";
import { Logo } from "@/shared/ui/logo";
import { DownloadStrip } from "./download-strip";
import { Stepper } from "./stepper";
import { DoneStep } from "./steps/done-step";
import { HotkeyStep } from "./steps/hotkey-step";
import { LanguagesStep } from "./steps/languages-step";
import { MicrophoneStep } from "./steps/microphone-step";
import { TryStep } from "./steps/try-step";
import { WelcomeStep } from "./steps/welcome-step";

const STEPS = ["Microphone", "Languages", "Hotkey", "Try it", "Done"] as const;

/** First-run setup: welcome, then five steps. */
export const Onboarding = ({ navigate }: { navigate: (r: Route) => void }) => {
  const { update } = useApp();
  const [step, setStep] = useState(-1);
  const next = () => {
    setStep((s) => s + 1);
  };
  const back = () => {
    setStep((s) => s - 1);
  };

  const complete = (openSettings: boolean) => {
    update((s) => ({ ...s, onboardingDone: true }));
    if (openSettings || !isTauri()) {
      navigate({ name: "settings", page: "general" });
      return;
    }
    void getCurrentWindow().close();
  };

  return (
    <div className="relative flex h-full flex-col">
      <div
        aria-hidden
        className="pointer-events-none absolute inset-x-0 top-0 h-80 bg-[radial-gradient(60%_100%_at_50%_0%,color-mix(in_oklch,var(--brand-from)_18%,transparent),transparent)]"
      />
      <header
        data-tauri-drag-region="deep"
        className="relative flex h-16 shrink-0 items-center justify-between px-8"
      >
        <div className="flex items-center gap-2">
          <Logo className="size-7" />
          <span className="font-display text-[15px] font-semibold">Sayra</span>
        </div>
        {step >= 0 ? <Stepper steps={STEPS} current={step} /> : null}
        <div className="w-[max(6rem,calc(var(--window-controls-width)-2rem))]" />
      </header>
      <main className="relative min-h-0 flex-1 overflow-y-auto">
        <div className="mx-auto flex min-h-full w-full max-w-[580px] flex-col justify-center px-6 py-8">
          {step === -1 ? <WelcomeStep onNext={next} /> : null}
          {step === 0 ? <MicrophoneStep onBack={back} onNext={next} /> : null}
          {step === 1 ? <LanguagesStep onBack={back} onNext={next} /> : null}
          {step === 2 ? <HotkeyStep onBack={back} onNext={next} /> : null}
          {step === 3 ? <TryStep onBack={back} onNext={next} /> : null}
          {step === 4 ? (
            <DoneStep
              onFinish={() => {
                complete(false);
              }}
              onSettings={() => {
                complete(true);
              }}
            />
          ) : null}
        </div>
      </main>
      <footer className="relative flex h-14 shrink-0 items-center justify-center px-8">
        {step >= 1 ? <DownloadStrip /> : null}
      </footer>
    </div>
  );
};
