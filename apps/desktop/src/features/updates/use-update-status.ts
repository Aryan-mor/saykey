import { useEffect, useState } from "react";
import type { UpdateStatus } from "@/shared/ipc/generated/UpdateStatus";
import { call, subscribe } from "@/shared/ipc/transport";

/** The updater's status, kept current. */
export const useUpdateStatus = (): UpdateStatus => {
  const [status, setStatus] = useState<UpdateStatus>({ kind: "idle" });
  useEffect(() => {
    let current = true;
    let heard = false;
    const off = subscribe("update://status", (next) => {
      heard = true;
      setStatus(next);
    });
    void call("updateStatus").then((first) => {
      if (current && !heard) {
        setStatus(first);
      }
    });
    return () => {
      current = false;
      off();
    };
  }, []);
  return status;
};
