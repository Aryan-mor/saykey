import { CheckCircle2Icon, MicIcon } from "lucide-react";
import { OS_NAMES } from "@/shared/lib/os-names";
import { useApp } from "@/shared/state/app-store";
import { Callout } from "@/shared/ui/callout";
import { PageHeader } from "@/shared/ui/page-header";
import { SettingRow, SettingsSection } from "@/shared/ui/settings-section";
import { Switch } from "@/shared/ui/switch";
import { LevelMeter } from "./level-meter";
import { MicPicker } from "./mic-picker";
import { useMicTest } from "./use-mic-test";

const DeviceCheck = ({ deviceId }: { deviceId: string | null }) => {
  const test = useMicTest(deviceId);
  const { os } = useApp().boot.system;
  if (test.error !== null) {
    return (
      <Callout tone="danger" title="This microphone is not working">
        {test.error}. Check that it is plugged in and that apps may use the microphone in{" "}
        {OS_NAMES[os].microphoneAccess}.
      </Callout>
    );
  }
  return (
    <div className="flex flex-col gap-2.5">
      <LevelMeter level={test.level} />
      <p className="flex items-center gap-1.5 text-[12.5px] text-muted-foreground">
        {test.heard ? (
          <>
            <CheckCircle2Icon className="size-3.5 text-success" /> Sounds good. Sayra can hear you.
          </>
        ) : (
          <>
            <MicIcon className="size-3.5" /> Say something to test your microphone.
          </>
        )}
      </p>
    </div>
  );
};

/** The live level of the chosen microphone, with a hint. */
export const MicCheck = () => {
  const { settings } = useApp();
  const deviceId = settings.microphone.deviceId;
  return <DeviceCheck key={deviceId ?? "default"} deviceId={deviceId} />;
};

/** Input device, a live test, and whether the microphone stays ready. */
export const MicrophonePage = () => {
  const { settings, patch } = useApp();
  return (
    <>
      <PageHeader title="Microphone" description="Sayra listens only while you hold the hotkey." />
      <SettingsSection title="Input">
        <SettingRow label="Microphone">
          <MicPicker />
        </SettingRow>
        <div className="px-4 py-4">
          <MicCheck />
        </div>
        <SettingRow
          label="Keep microphone ready"
          description="Opening the microphone after the hotkey can delay listening by about a second. Turn this on to keep it ready so dictation starts immediately. Speech is still recognized only while you dictate."
          htmlFor="keep-warm"
        >
          <Switch
            id="keep-warm"
            checked={settings.microphone.keepWarm}
            onCheckedChange={(keepWarm) => {
              patch("microphone", { keepWarm });
            }}
          />
        </SettingRow>
      </SettingsSection>
      <Callout>A headset or a close microphone gives the best accuracy in noisy rooms.</Callout>
    </>
  );
};
