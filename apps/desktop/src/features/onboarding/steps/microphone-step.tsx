import { MicPicker } from "@/features/microphone/mic-picker";
import { MicCheck } from "@/features/microphone/microphone-page";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { StepFrame } from "../step-frame";

/** Choose and test the microphone. */
export const MicrophoneStep = ({ onBack, onNext }: { onBack: () => void; onNext: () => void }) => (
  <StepFrame
    title="Check your microphone"
    description="Pick the microphone you want to use and say a few words."
    footer={
      <>
        <Button variant="ghost" onClick={onBack}>
          Back
        </Button>
        <Button onClick={onNext}>Continue</Button>
      </>
    }
  >
    <Card className="flex flex-col gap-5 p-5">
      <MicPicker />
      <MicCheck />
    </Card>
  </StepFrame>
);
