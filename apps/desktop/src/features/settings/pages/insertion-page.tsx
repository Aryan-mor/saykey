import { PlusIcon, Trash2Icon } from "lucide-react";
import { useState } from "react";
import { z } from "zod";
import type { InsertMethod } from "@/shared/ipc/generated/InsertMethod";
import type { Os } from "@/shared/ipc/generated/Os";
import { OS_NAMES } from "@/shared/lib/os-names";
import { useApp } from "@/shared/state/app-store";
import { Button } from "@/shared/ui/button";
import { Callout } from "@/shared/ui/callout";
import { Dialog } from "@/shared/ui/dialog";
import { Input } from "@/shared/ui/input";
import { PageHeader } from "@/shared/ui/page-header";
import { Segmented } from "@/shared/ui/segmented";
import { Select, type SelectOption } from "@/shared/ui/select";
import { SettingRow, SettingsSection } from "@/shared/ui/settings-section";
import { Slider } from "@/shared/ui/slider";
import { Switch } from "@/shared/ui/switch";

const METHOD_HELP: Record<InsertMethod, string> = {
  auto: "Pastes longer text and types single characters. Best for most apps.",
  paste: "Always pastes through the clipboard. Fast, works with every language.",
  type: "Types the text key by key. Use for apps that block pasting.",
};

const METHODS: SelectOption<InsertMethod>[] = [
  { value: "auto", label: "Automatic" },
  { value: "paste", label: "Paste" },
  { value: "type", label: "Type" },
];

const programSchema = (os: Os) =>
  z
    .string()
    .trim()
    .toLowerCase()
    .regex(
      os === "windows" ? /^[\w .()-]+\.exe$/ : /^[\w .()+-]+$/,
      `Enter a program file name, like ${OS_NAMES[os].programExample}`,
    );

const AddRuleDialog = ({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) => {
  const { settings, patch, boot } = useApp();
  const { os } = boot.system;
  const [exe, setExe] = useState("");
  const [method, setMethod] = useState<InsertMethod>("type");
  const [error, setError] = useState<string | null>(null);
  const rules = settings.insertion.appRules;

  const submit = () => {
    const parsed = programSchema(os).safeParse(exe);
    if (!parsed.success) {
      setError(parsed.error.issues[0]?.message ?? "Invalid name");
      return;
    }
    if (rules.length >= boot.limits.appRulesMax) {
      setError(`You can add up to ${boot.limits.appRulesMax} rules.`);
      return;
    }
    const others = rules.filter((r) => r.exe !== parsed.data);
    patch("insertion", { appRules: [...others, { exe: parsed.data, method }] });
    setExe("");
    setError(null);
    onOpenChange(false);
  };

  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title="Add an app rule"
      description="Use a different insertion method in one program."
      footer={
        <>
          <Button
            variant="ghost"
            onClick={() => {
              onOpenChange(false);
            }}
          >
            Cancel
          </Button>
          <Button onClick={submit}>Add rule</Button>
        </>
      }
    >
      <form
        className="flex flex-col gap-3"
        onSubmit={(e) => {
          e.preventDefault();
          submit();
        }}
      >
        <label className="flex flex-col gap-1.5 text-sm font-medium">
          Program
          <Input
            autoFocus
            placeholder={OS_NAMES[os].programExample}
            value={exe}
            aria-invalid={error !== null}
            onChange={(e) => {
              setExe(e.target.value);
              setError(null);
            }}
          />
          {error === null ? null : (
            <span className="text-xs font-normal text-destructive">{error}</span>
          )}
        </label>
        <div className="flex flex-col gap-1.5 text-sm font-medium">
          Method
          <Select ariaLabel="Method" value={method} options={METHODS} onChange={setMethod} />
        </div>
      </form>
    </Dialog>
  );
};

/** What this system keeps Saykey from doing. */
const SystemLimits = () => {
  const { os, desktopShortcut } = useApp().boot.system;
  if (os === "windows") {
    return (
      <Callout title="Apps running as administrator">
        Windows does not let normal apps type into elevated windows. Saykey copies the text instead
        and tells you to press Ctrl+V.
      </Callout>
    );
  }
  return desktopShortcut ? (
    <Callout title="App rules on Wayland">
      Wayland does not tell Saykey which app you are using, so rules only work in older (X11) apps.
      In a terminal, press Ctrl+Shift+V to paste the text yourself.
    </Callout>
  ) : null;
};

/** How text gets into apps, and per-app exceptions. */
export const InsertionPage = () => {
  const { settings, patch, boot } = useApp();
  const ins = settings.insertion;
  const [delay, setDelay] = useState(ins.restoreDelayMs);
  const [adding, setAdding] = useState(false);
  const range = boot.limits.restoreDelayMs;
  return (
    <>
      <PageHeader
        title="Insertion"
        description="How the text gets into the app you are typing in."
      />
      <SettingsSection title="Method">
        <SettingRow label="Insert by" description={METHOD_HELP[ins.method]}>
          <Segmented
            ariaLabel="Insert by"
            value={ins.method}
            onChange={(method) => {
              patch("insertion", { method });
            }}
            segments={METHODS.map((m) => ({ value: m.value, label: m.label }))}
          />
        </SettingRow>
        <SettingRow
          label="Keep my clipboard"
          description="Puts back what you had copied after pasting. Dictated text never enters clipboard history."
          htmlFor="restore"
        >
          <Switch
            id="restore"
            checked={ins.restoreClipboard}
            onCheckedChange={(v) => {
              patch("insertion", { restoreClipboard: v });
            }}
          />
        </SettingRow>
        <SettingRow
          label="Restore after"
          description="Raise this if an app sometimes pastes your old clipboard instead."
          disabled={!ins.restoreClipboard}
        >
          <Slider
            ariaLabel="Restore after"
            value={delay}
            min={range.min}
            max={range.max}
            step={50}
            onChange={setDelay}
            onCommit={(v) => {
              patch("insertion", { restoreDelayMs: v });
            }}
          />
          <span className="w-14 text-end text-[13px] text-muted-foreground tabular-nums">
            {delay} ms
          </span>
        </SettingRow>
      </SettingsSection>
      <SettingsSection
        title="App rules"
        description="Exceptions for programs that need a different method."
        action={
          <Button
            size="sm"
            variant="outline"
            onClick={() => {
              setAdding(true);
            }}
          >
            <PlusIcon /> Add rule
          </Button>
        }
      >
        {ins.appRules.length === 0 ? (
          <p className="px-4 py-5 text-[13px] text-muted-foreground">
            No rules. Every app uses the method above.
          </p>
        ) : (
          ins.appRules.map((rule) => (
            <SettingRow
              key={rule.exe}
              label={<span className="font-mono text-[13px]">{rule.exe}</span>}
            >
              <Select
                ariaLabel={`Method for ${rule.exe}`}
                value={rule.method}
                options={METHODS}
                className="min-w-32"
                onChange={(method) => {
                  patch("insertion", {
                    appRules: ins.appRules.map((r) => (r.exe === rule.exe ? { ...r, method } : r)),
                  });
                }}
              />
              <Button
                size="icon"
                variant="ghost"
                aria-label={`Remove rule for ${rule.exe}`}
                onClick={() => {
                  patch("insertion", { appRules: ins.appRules.filter((r) => r.exe !== rule.exe) });
                }}
              >
                <Trash2Icon />
              </Button>
            </SettingRow>
          ))
        )}
      </SettingsSection>
      <SystemLimits />
      <AddRuleDialog open={adding} onOpenChange={setAdding} />
    </>
  );
};
