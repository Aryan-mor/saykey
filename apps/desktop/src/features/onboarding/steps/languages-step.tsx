import { ArrowRightIcon } from "lucide-react";
import { useEffect } from "react";
import { LanguagePicker } from "@/features/languages/language-picker";
import { MissingLanguages, PlanCard } from "@/features/languages/plan-card";
import { call } from "@/shared/ipc/transport";
import { formatBytes } from "@/shared/lib/format";
import { useApp } from "@/shared/state/app-store";
import { installProgress } from "@/shared/state/model-progress";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { StepFrame } from "../step-frame";

/** Choose languages; starts the model download. */
export const LanguagesStep = ({ onBack, onNext }: { onBack: () => void; onNext: () => void }) => {
  const { settings, patch, plan, boot, statuses } = useApp();
  const selected = settings.languages.selected;
  const progress = installProgress(boot.catalog, plan, statuses);

  useEffect(() => {
    if (selected.length === 0 && boot.system.suggested.length > 0) {
      patch("languages", { selected: boot.system.suggested.slice(0, boot.limits.maxLanguages) });
    }
    // Only on first show: suggest languages from the keyboard layouts once.
    // eslint-disable-next-line react-hooks/exhaustive-deps -- run once on mount
  }, []);

  const next = () => {
    if (!progress.complete) {
      void call("installModels");
    }
    onNext();
  };

  return (
    <StepFrame
      title="Which languages do you speak?"
      description="Add every language you might dictate in. Saykey detects which one you are speaking."
      footer={
        <>
          <Button variant="ghost" onClick={onBack}>
            Back
          </Button>
          <Button onClick={next} disabled={plan.packs.length === 0}>
            {progress.complete
              ? "Continue"
              : `Download ${formatBytes(progress.totalBytes - progress.doneBytes)}`}
            <ArrowRightIcon />
          </Button>
        </>
      }
    >
      <Card className="p-4">
        <LanguagePicker
          value={selected}
          suggested={boot.system.suggested}
          onChange={(langs) => {
            patch("languages", { selected: langs });
          }}
        />
      </Card>
      <MissingLanguages plan={plan} />
      <PlanCard plan={plan} readOnly />
      {plan.packs.length > 0 ? (
        <p className="text-[12.5px] text-muted-foreground">
          The download continues in the background while you finish setup.
        </p>
      ) : null}
    </StepFrame>
  );
};
