import { FileTextIcon, ShieldCheckIcon } from "lucide-react";
import { useState } from "react";
import { call } from "@/shared/ipc/transport";
import { formatPercent } from "@/shared/lib/format";
import { useApp } from "@/shared/state/app-store";
import { Button } from "@/shared/ui/button";
import { Callout } from "@/shared/ui/callout";
import { PageHeader } from "@/shared/ui/page-header";
import { SettingRow, SettingsSection } from "@/shared/ui/settings-section";
import { Slider } from "@/shared/ui/slider";
import { Spinner } from "@/shared/ui/spinner";
import { Switch } from "@/shared/ui/switch";

type VerifyState = { kind: "idle" } | { kind: "running" } | { kind: "done"; bad: string[] };

const VerifyResult = ({ state }: { state: VerifyState }) => {
  if (state.kind !== "done") {
    return null;
  }
  if (state.bad.length === 0) {
    return <Callout tone="brand">All installed models are intact.</Callout>;
  }
  return (
    <Callout tone="warning" title="Some models were damaged and removed">
      {state.bad.join(", ")}. Download them again from Languages & models.
    </Callout>
  );
};

/** Performance and diagnostics. */
export const AdvancedPage = () => {
  const { settings, patch, boot, refreshStatuses } = useApp();
  const adv = settings.advanced;
  const lim = boot.limits;
  const [threads, setThreads] = useState(adv.threads);
  const [beam, setBeam] = useState(adv.beam);
  const [confidence, setConfidence] = useState(settings.languages.lidConfidence);
  const [verify, setVerify] = useState<VerifyState>({ kind: "idle" });
  const maxThreads = Math.min(lim.threads.max, boot.system.cpuThreads);

  const runVerify = () => {
    setVerify({ kind: "running" });
    void call("verifyModels").then((bad) => {
      setVerify({ kind: "done", bad });
      refreshStatuses();
    });
  };

  return (
    <>
      <PageHeader
        title="Advanced"
        description="Tune speed against accuracy. The defaults suit most PCs."
      />
      <SettingsSection title="Performance">
        <SettingRow
          label="CPU threads"
          description={`This computer has ${boot.system.cpuThreads} logical processors.`}
        >
          <Slider
            ariaLabel="CPU threads"
            value={threads}
            min={lim.threads.min}
            max={maxThreads}
            step={1}
            onChange={setThreads}
            onCommit={(v) => {
              patch("advanced", { threads: v });
            }}
          />
          <span className="w-8 text-end text-[13px] text-muted-foreground tabular-nums">
            {threads}
          </span>
        </SettingRow>
        <SettingRow
          label="Search width"
          description="Higher is a little more accurate and a little slower."
        >
          <Slider
            ariaLabel="Search width"
            value={beam}
            min={lim.beam.min}
            max={lim.beam.max}
            step={1}
            onChange={setBeam}
            onCommit={(v) => {
              patch("advanced", { beam: v });
            }}
          />
          <span className="w-8 text-end text-[13px] text-muted-foreground tabular-nums">
            {beam}
          </span>
        </SettingRow>
        <SettingRow
          label="Save power on battery"
          description="Uses a faster, lighter decoder when unplugged."
          htmlFor="battery"
        >
          <Switch
            id="battery"
            checked={adv.lowCpuOnBattery}
            onCheckedChange={(v) => {
              patch("advanced", { lowCpuOnBattery: v });
            }}
          />
        </SettingRow>
      </SettingsSection>
      <SettingsSection title="Language detection">
        <SettingRow
          label="Switch confidence"
          description="How sure Saykey must be before switching to another language mid-sentence."
        >
          <Slider
            ariaLabel="Switch confidence"
            value={confidence}
            min={lim.lidConfidence.min}
            max={lim.lidConfidence.max}
            step={0.01}
            onChange={setConfidence}
            onCommit={(v) => {
              patch("languages", { lidConfidence: v });
            }}
          />
          <span className="w-10 text-end text-[13px] text-muted-foreground tabular-nums">
            {formatPercent(confidence)}
          </span>
        </SettingRow>
      </SettingsSection>
      <SettingsSection title="Diagnostics">
        <SettingRow
          label="Check models"
          description="Re-verifies every installed model file against its checksum."
        >
          <Button
            size="sm"
            variant="outline"
            disabled={verify.kind === "running"}
            onClick={runVerify}
          >
            {verify.kind === "running" ? <Spinner /> : <ShieldCheckIcon />} Verify
          </Button>
        </SettingRow>
        <SettingRow label="Logs" description="Attach these when reporting a problem.">
          <Button size="sm" variant="outline" onClick={() => void call("openLogs")}>
            <FileTextIcon /> Open logs
          </Button>
        </SettingRow>
      </SettingsSection>
      <VerifyResult state={verify} />
    </>
  );
};
