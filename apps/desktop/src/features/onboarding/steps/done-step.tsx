import { PartyPopperIcon } from "lucide-react";
import type { ReactNode } from "react";
import { languageName } from "@/features/languages/language-utils";
import { OS_NAMES } from "@/shared/lib/os-names";
import { useApp } from "@/shared/state/app-store";
import { useHotkeyKeys } from "@/shared/state/use-hotkey-keys";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { Kbd, KeyCombo } from "@/shared/ui/kbd";
import { Switch } from "@/shared/ui/switch";

const Tip = ({ keys, children }: { keys: ReactNode; children: ReactNode }) => (
  <div className="flex items-center justify-between gap-4 px-4 py-2.5 text-[13px]">
    <span className="text-muted-foreground">{children}</span>
    {keys}
  </div>
);

/** Setup finished: a cheat sheet and the start-up choice. */
export const DoneStep = ({
  onFinish,
  onSettings,
}: {
  onFinish: () => void;
  onSettings: () => void;
}) => {
  const { settings, patch, boot } = useApp();
  const keys = useHotkeyKeys();
  const names = OS_NAMES[boot.system.os];
  const langs = settings.languages.selected.map((l) => languageName(boot.catalog, l)).join(", ");
  return (
    <div className="flex flex-col gap-6 animate-in fade-in-0 slide-in-from-bottom-2 duration-300">
      <div className="flex flex-col items-center gap-3 text-center">
        <span className="grid size-14 place-items-center rounded-2xl bg-gradient-to-br from-brand-from to-brand-to text-primary-foreground shadow-lg">
          <PartyPopperIcon className="size-7" />
        </span>
        <h1 className="font-display text-[26px] font-semibold tracking-tight">You’re all set</h1>
        <p className="max-w-md text-[14px] text-muted-foreground">
          Saykey lives in the {names.tray}. Dictate in {langs || "your languages"} from any app.
        </p>
      </div>
      <Card className="divide-y">
        <Tip keys={<KeyCombo keys={keys} />}>Hold to dictate</Tip>
        {boot.system.desktopShortcut ? null : (
          <>
            <Tip keys={<Kbd>Esc</Kbd>}>Cancel while recording</Tip>
            <Tip keys={<KeyCombo keys={[...keys, "Shift"]} />}>Switch language</Tip>
          </>
        )}
        <div className="flex items-center justify-between gap-4 px-4 py-3">
          <label htmlFor="autostart" className="text-[13px] font-medium">
            {names.autostart}
          </label>
          <Switch
            id="autostart"
            checked={settings.general.startWithWindows}
            onCheckedChange={(v) => {
              patch("general", { startWithWindows: v });
            }}
          />
        </div>
      </Card>
      <div className="flex justify-center gap-2">
        <Button variant="ghost" onClick={onSettings}>
          Open settings
        </Button>
        <Button size="lg" onClick={onFinish} className="min-w-40">
          Start dictating
        </Button>
      </div>
    </div>
  );
};
