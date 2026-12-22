import { z } from "zod";

/** Every settings page, in sidebar order. */
export const SETTINGS_PAGES = [
  "general",
  "hotkey",
  "microphone",
  "languages",
  "text",
  "dictionary",
  "insertion",
  "history",
  "privacy",
  "advanced",
  "about",
] as const;

const settingsPage = z.enum(SETTINGS_PAGES);
export type SettingsPage = z.infer<typeof settingsPage>;

/** Where the settings window is. */
export type Route = { name: "onboarding" } | { name: "settings"; page: SettingsPage };

const DEFAULT_ROUTE: Route = { name: "settings", page: "general" };

/** Parses `#/settings/hotkey` (or a route from the Rust side); unknown routes go to General. */
export const parseRoute = (raw: string): Route => {
  const [head, page] = raw.replace(/^#?\/?/, "").split("/");
  if (head === "onboarding") {
    return { name: "onboarding" };
  }
  const parsed = settingsPage.safeParse(page);
  return head === "settings" && parsed.success
    ? { name: "settings", page: parsed.data }
    : DEFAULT_ROUTE;
};

/** The hash for a route. */
export const routeHash = (route: Route): string =>
  route.name === "onboarding" ? "#/onboarding" : `#/settings/${route.page}`;
