import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";
import { isTauri } from "@/shared/ipc/transport";

interface WindowFrame {
  /** True when the system draws no title bar, so the app has to. */
  frameless: boolean;
  maximized: boolean;
}

const NATIVE: WindowFrame = { frameless: false, maximized: false };

/** Whether the window needs our own title bar buttons, and whether it is maximized. */
export const useWindowFrame = (): WindowFrame => {
  const [frame, setFrame] = useState(NATIVE);
  useEffect(() => {
    if (!isTauri()) {
      return;
    }
    const appWindow = getCurrentWindow();
    let active = true;
    const read = async () => {
      const [decorated, maximized] = await Promise.all([
        appWindow.isDecorated(),
        appWindow.isMaximized(),
      ]);
      if (active) {
        setFrame({ frameless: !decorated, maximized });
      }
    };
    void read();
    const unlisten = appWindow.onResized(() => void read());
    return () => {
      active = false;
      void unlisten.then((off) => {
        off();
      });
    };
  }, []);
  return frame;
};
