import { useEffect, useState } from "react";
import { call, subscribe } from "@/shared/ipc/transport";

const DECAY = 0.82;
const HEARD_THRESHOLD = 0.18;

/** The mic test state while a component is mounted. */
export interface MicTest {
  level: number;
  peak: number;
  heard: boolean;
  error: string | null;
}

/** Runs the microphone test on `deviceId` while mounted; levels decay smoothly. Remount to reset. */
export const useMicTest = (deviceId: string | null): MicTest => {
  const [test, setTest] = useState<MicTest>({ level: 0, peak: 0, heard: false, error: null });
  useEffect(() => {
    let alive = true;
    const offLevel = subscribe("mic://level", (raw) => {
      setTest((t) => {
        const level = Math.max(raw, t.level * DECAY);
        return {
          ...t,
          level,
          peak: Math.max(t.peak * 0.995, level),
          heard: t.heard || raw > HEARD_THRESHOLD,
        };
      });
    });
    const fail = (error: string) => {
      if (alive) {
        setTest((t) => ({ ...t, error }));
      }
    };
    const offError = subscribe("mic://error", fail);
    call("micTestStart", { deviceId }).catch((e: unknown) => {
      fail(String(e));
    });
    return () => {
      alive = false;
      offLevel();
      offError();
      void call("micTestStop");
    };
  }, [deviceId]);
  return test;
};
