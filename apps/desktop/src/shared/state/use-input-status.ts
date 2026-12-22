import { useEffect, useState } from "react";
import type { InputStatus } from "@/shared/ipc/generated/InputStatus";
import { call } from "@/shared/ipc/transport";
import { useApp } from "./app-store";

const POLL_MS = 2000;

/** Whether typing and the desktop's shortcut work; both change outside Saykey, so it keeps asking. */
export const useInputStatus = (): InputStatus | null => {
  const { asksForTyping, desktopShortcut } = useApp().boot.system;
  const changes = asksForTyping || desktopShortcut;
  const [status, setStatus] = useState<InputStatus | null>(null);

  useEffect(() => {
    if (!changes) {
      return undefined;
    }
    let live = true;
    const ask = async () => {
      const next = await call("inputStatus");
      if (live) {
        setStatus(next);
      }
    };
    void ask();
    const timer = window.setInterval(() => {
      void ask();
    }, POLL_MS);
    return () => {
      live = false;
      window.clearInterval(timer);
    };
  }, [changes]);

  return status;
};
