import type { EventName, Events } from "../events";

type Listeners = { [K in EventName]: Set<(payload: Events[K]) => void> };

const listeners: Listeners = {
  "app://navigate": new Set(),
  "app://status": new Set(),
  "hotkey://held": new Set(),
  "hotkey://recorded": new Set(),
  "hud://event": new Set(),
  "hud://levels": new Set(),
  "mic://error": new Set(),
  "mic://level": new Set(),
  "models://status": new Set(),
  "practice://text": new Set(),
  "settings://changed": new Set(),
  "update://status": new Set(),
};

/** Delivers a mock event to its subscribers. */
export const emit = <K extends EventName>(name: K, payload: Events[K]): void => {
  listeners[name].forEach((handler) => {
    handler(payload);
  });
};

/** Adds a mock event subscriber; returns the unsubscribe function. */
export const on = <K extends EventName>(
  name: K,
  handler: (payload: Events[K]) => void,
): (() => void) => {
  listeners[name].add(handler);
  return () => {
    listeners[name].delete(handler);
  };
};

/** The number of subscribers to an event. */
export const listenerCount = (name: EventName): number => listeners[name].size;
