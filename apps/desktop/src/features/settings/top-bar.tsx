import { ChevronRightIcon, MoonIcon, PanelLeftIcon, SunIcon } from "lucide-react";
import type { SettingsPage } from "@/app/routes";
import { useApp } from "@/shared/state/app-store";
import { Button } from "@/shared/ui/button";
import { pageTrail } from "./nav";

const ThemeToggle = () => {
  const { patch } = useApp();
  const toggle = () => {
    const isDark = document.documentElement.classList.contains("dark");
    patch("general", { theme: isDark ? "light" : "dark" });
  };
  return (
    <Button size="icon" variant="ghost" aria-label="Switch light or dark theme" onClick={toggle}>
      <SunIcon className="hidden dark:block" />
      <MoonIcon className="dark:hidden" />
    </Button>
  );
};

/** The window's title bar: sidebar toggle, where you are, and the theme switch. */
export const TopBar = ({
  page,
  collapsed,
  onToggleSidebar,
}: {
  page: SettingsPage;
  collapsed: boolean;
  onToggleSidebar: () => void;
}) => {
  const trail = pageTrail(page);
  return (
    <div
      data-tauri-drag-region="deep"
      className="flex h-(--title-bar-height) shrink-0 items-center gap-2 pe-[calc(var(--window-controls-width)+0.5rem)]"
    >
      <Button
        size="icon"
        variant="ghost"
        aria-label="Toggle sidebar"
        aria-expanded={!collapsed}
        onClick={onToggleSidebar}
      >
        <PanelLeftIcon />
      </Button>
      <span className="h-4 w-px bg-border" />
      {trail === null ? null : (
        <p className="flex flex-1 items-center gap-1.5 ps-1 text-[13px] text-muted-foreground">
          {trail.group}
          <ChevronRightIcon className="size-3.5" />
          <span className="font-medium text-foreground">{trail.label}</span>
        </p>
      )}
      <ThemeToggle />
    </div>
  );
};
