import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { CommandArgs, CommandName, Commands } from "./commands";
import type { EventName, Events } from "./events";

/** The browser-preview backend, loaded only outside Tauri. */
const loadMock = () => import("./mock/mock-backend");

/** True inside the Tauri app; false in a plain browser, where the mock backend answers. */
export const isTauri = (): boolean => "__TAURI_INTERNALS__" in window;

/** `saveSettings` → `save_settings`, the Rust function's name. */
export const commandName = (name: CommandName): string =>
  name.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);

/** Calls a Rust command. */
export const call = <K extends CommandName>(
  name: K,
  ...args: CommandArgs<K>
): Promise<Commands[K]["result"]> => {
  if (!isTauri()) {
    return loadMock().then((m) => m.mockCall(name, args));
  }
  const payload: Record<string, unknown> = args[0] ?? {};
  return invoke<Commands[K]["result"]>(commandName(name), payload);
};

/** Subscribes to a Rust event; returns the unsubscribe function. */
export const subscribe = <K extends EventName>(
  name: K,
  handler: (payload: Events[K]) => void,
): (() => void) => {
  const attach = isTauri()
    ? listen<Events[K]>(name, (e) => {
        handler(e.payload);
      })
    : loadMock().then((m) => m.mockSubscribe(name, handler));
  let active = true;
  let unlisten: (() => void) | undefined;
  void attach.then((fn) => {
    if (active) {
      unlisten = fn;
    } else {
      fn();
    }
  });
  return () => {
    active = false;
    unlisten?.();
  };
};
