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

/** One sidebar entry. */
export interface NavItem {
  page: SettingsPage;
  label: string;
  icon: LucideIcon;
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
      { page: "general", label: "General", icon: SlidersHorizontalIcon },
      { page: "hotkey", label: "Hotkey", icon: KeyboardIcon },
      { page: "microphone", label: "Microphone", icon: MicIcon },
      { page: "languages", label: "Languages & models", icon: LanguagesIcon },
    ],
  },
  {
    title: "Text",
    items: [
      { page: "text", label: "Text & cleanup", icon: TypeIcon },
      { page: "dictionary", label: "Dictionary", icon: BookTextIcon },
      { page: "insertion", label: "Insertion", icon: MousePointerClickIcon },
    ],
  },
  {
    title: "Data & system",
    items: [
      { page: "history", label: "History", icon: HistoryIcon },
      { page: "privacy", label: "Privacy", icon: ShieldCheckIcon },
      { page: "advanced", label: "Advanced", icon: CpuIcon },
      { page: "about", label: "About", icon: InfoIcon },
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
