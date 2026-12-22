import type { Route, SettingsPage } from "@/app/routes";
import { cn } from "@/shared/lib/cn";
import { bindingKeys } from "@/shared/lib/hotkey-label";
import { useApp } from "@/shared/state/app-store";
import { KeyCombo } from "@/shared/ui/kbd";
import { Logo } from "@/shared/ui/logo";
import { Tooltip } from "@/shared/ui/tooltip";
import { NAV, type NavItem } from "./nav";
import { StatusPill } from "./status-pill";

interface NavButtonProps {
  item: NavItem;
  active: boolean;
  collapsed: boolean;
  onSelect: () => void;
}

const NavButton = ({ item, active, collapsed, onSelect }: NavButtonProps) => {
  const Icon = item.icon;
  const button = (
    <button
      type="button"
      aria-current={active ? "page" : undefined}
      aria-label={collapsed ? item.label : undefined}
      onClick={onSelect}
      className={cn(
        "group flex h-9 items-center gap-2.5 rounded-lg px-1.5 text-[13.5px] text-foreground/80 transition-colors outline-none hover:bg-accent/60 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50",
        active && "bg-accent font-semibold text-accent-foreground hover:bg-accent",
      )}
    >
      <span
        className={cn(
          "grid size-6 shrink-0 place-items-center rounded-lg text-candy-ink transition-transform group-hover:scale-110 group-hover:-rotate-6",
          item.tone,
        )}
      >
        <Icon className="size-3.5" strokeWidth={2.4} />
      </span>
      {collapsed ? null : <span className="truncate">{item.label}</span>}
    </button>
  );
  return collapsed ? <Tooltip content={item.label}>{button}</Tooltip> : button;
};

const HotkeyHint = () => {
  const { settings } = useApp();
  return (
    <div className="m-3 mt-0 rounded-xl border bg-card p-3">
      <p className="text-[11.5px] text-muted-foreground">
        {settings.hotkey.paused ? "Hotkey paused" : "Hold to dictate"}
      </p>
      <KeyCombo keys={bindingKeys(settings.hotkey.binding)} className="mt-1.5" />
    </div>
  );
};

/** The settings navigation; collapsed, it shows icons only. */
export const Sidebar = ({
  page,
  collapsed,
  navigate,
}: {
  page: SettingsPage;
  collapsed: boolean;
  navigate: (r: Route) => void;
}) => (
  <aside
    className={cn(
      "flex shrink-0 flex-col overflow-hidden transition-[width] duration-200",
      collapsed ? "w-15" : "w-58",
    )}
  >
    <div className="flex h-18 items-center gap-2.5 px-3">
      <Logo className="size-9" />
      {collapsed ? null : (
        <div className="flex flex-col items-start gap-1">
          <span className="font-display text-[15px] leading-none font-bold">Saykey</span>
          <StatusPill />
        </div>
      )}
    </div>
    <nav
      className="flex flex-1 flex-col gap-3 overflow-x-hidden overflow-y-auto px-3 pb-4"
      aria-label="Settings"
    >
      {NAV.map((group) => (
        <div key={group.title} className="flex flex-col gap-0.5">
          {collapsed ? null : (
            <p className="px-1.5 pb-1 text-xs font-medium text-muted-foreground">{group.title}</p>
          )}
          {group.items.map((item) => (
            <NavButton
              key={item.page}
              item={item}
              active={item.page === page}
              collapsed={collapsed}
              onSelect={() => {
                navigate({ name: "settings", page: item.page });
              }}
            />
          ))}
        </div>
      ))}
    </nav>
    {collapsed ? null : <HotkeyHint />}
  </aside>
);
