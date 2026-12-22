import { RefreshCwIcon } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import type { DeviceInfo } from "@/shared/ipc/generated/DeviceInfo";
import { call } from "@/shared/ipc/transport";
import { useApp } from "@/shared/state/app-store";
import { Button } from "@/shared/ui/button";
import { Select } from "@/shared/ui/select";
import { Tooltip } from "@/shared/ui/tooltip";

const DEFAULT = "__default__";

/** Chooses the input device; "System default" follows the system. */
export const MicPicker = () => {
  const { settings, patch } = useApp();
  const [devices, setDevices] = useState<DeviceInfo[]>([]);
  const refresh = useCallback(() => {
    void call("listMicrophones").then(setDevices);
  }, []);
  useEffect(refresh, [refresh]);

  const fallback = devices.find((d) => d.isDefault)?.name;
  const options = [
    { value: DEFAULT, label: "System default", hint: fallback },
    ...devices.map((d) => ({ value: d.id, label: d.name })),
  ];
  const current = settings.microphone.deviceId ?? DEFAULT;
  const missing =
    current !== DEFAULT && devices.length > 0 && !devices.some((d) => d.id === current);
  return (
    <div className="flex items-center gap-2">
      <Select
        ariaLabel="Microphone"
        className="w-72"
        value={missing ? DEFAULT : current}
        options={options}
        onChange={(v) => {
          patch("microphone", { deviceId: v === DEFAULT ? null : v });
        }}
      />
      <Tooltip content="Refresh devices">
        <Button size="icon" variant="ghost" aria-label="Refresh devices" onClick={refresh}>
          <RefreshCwIcon />
        </Button>
      </Tooltip>
    </div>
  );
};
