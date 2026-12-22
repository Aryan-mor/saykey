import {
  BookTextIcon,
  CpuIcon,
  HistoryIcon,
  InfoIcon,
  KeyboardIcon,
  LanguagesIcon,
  MicIcon,
  MousePointerClickIcon,
  ShieldCheckIcon,
  SlidersHorizontalIcon,
  TypeIcon,
  type LucideIcon,
} from "lucide-react";
import type { SettingsPage } from "@/app/routes";

/** One sidebar entry; `tone` is the candy colour behind its icon. */
export interface NavItem {
  page: SettingsPage;
  label: string;
  icon: LucideIcon;
  tone: string;
}

interface NavGroup {
  title: string;
  items: readonly NavItem[];
}

/** The sidebar, in display order. */
export const NAV: readonly NavGroup[] = [
  {
    title: "Dictation",
    items: [
      { page: "general", label: "General", icon: SlidersHorizontalIcon, tone: "bg-candy-pink" },
      { page: "hotkey", label: "Hotkey", icon: KeyboardIcon, tone: "bg-candy-lemon" },
      { page: "microphone", label: "Microphone", icon: MicIcon, tone: "bg-candy-mint" },
      { page: "languages", label: "Languages & models", icon: LanguagesIcon, tone: "bg-candy-sky" },
    ],
  },
  {
    title: "Text",
    items: [
      { page: "text", label: "Text & cleanup", icon: TypeIcon, tone: "bg-candy-grape" },
      { page: "dictionary", label: "Dictionary", icon: BookTextIcon, tone: "bg-candy-pink" },
      { page: "insertion", label: "Insertion", icon: MousePointerClickIcon, tone: "bg-candy-mint" },
    ],
  },
  {
    title: "Data & system",
    items: [
      { page: "history", label: "History", icon: HistoryIcon, tone: "bg-candy-lemon" },
      { page: "privacy", label: "Privacy", icon: ShieldCheckIcon, tone: "bg-candy-sky" },
      { page: "advanced", label: "Advanced", icon: CpuIcon, tone: "bg-candy-grape" },
      { page: "about", label: "About", icon: InfoIcon, tone: "bg-candy-pink" },
    ],
  },
];

/** The group title and label of a page, for the top bar. */
export const pageTrail = (page: SettingsPage): { group: string; label: string } | null => {
  for (const group of NAV) {
    const item = group.items.find((i) => i.page === page);
    if (item) {
      return { group: group.title, label: item.label };
    }
  }
  return null;
};
