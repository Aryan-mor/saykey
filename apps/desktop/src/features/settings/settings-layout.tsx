import { useEffect, useRef, useState } from "react";
import type { Route, SettingsPage } from "@/app/routes";
import { DictionaryPage } from "@/features/dictionary/dictionary-page";
import { HistoryPage } from "@/features/history/history-page";
import { HotkeyPage } from "@/features/hotkey/hotkey-page";
import { TypingAccess } from "@/features/input-access/typing-access";
import { LanguagesPage } from "@/features/languages/languages-page";
import { MicrophonePage } from "@/features/microphone/microphone-page";
import { useApp } from "@/shared/state/app-store";
import { Callout } from "@/shared/ui/callout";
import { AboutPage } from "./pages/about-page";
import { AdvancedPage } from "./pages/advanced-page";
import { GeneralPage } from "./pages/general-page";
import { InsertionPage } from "./pages/insertion-page";
import { PrivacyPage } from "./pages/privacy-page";
import { TextPage } from "./pages/text-page";
import { SetupBanner } from "./setup-banner";
import { Sidebar } from "./sidebar";
import { TopBar } from "./top-bar";

const PAGES: Record<SettingsPage, () => React.JSX.Element> = {
  general: GeneralPage,
  hotkey: HotkeyPage,
  microphone: MicrophonePage,
  languages: LanguagesPage,
  text: TextPage,
  dictionary: DictionaryPage,
  insertion: InsertionPage,
  history: HistoryPage,
  privacy: PrivacyPage,
  advanced: AdvancedPage,
  about: AboutPage,
};

/** The settings window: sidebar, top bar and the current page on a raised panel. */
export const SettingsLayout = ({
  page,
  navigate,
}: {
  page: SettingsPage;
  navigate: (r: Route) => void;
}) => {
  const { saveError } = useApp();
  const [collapsed, setCollapsed] = useState(false);
  const scroller = useRef<HTMLElement>(null);
  const Page = PAGES[page];
  useEffect(() => {
    scroller.current?.scrollTo({ top: 0 });
  }, [page]);
  return (
    <div className="flex h-full bg-sidebar">
      <Sidebar page={page} collapsed={collapsed} navigate={navigate} />
      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar
          page={page}
          collapsed={collapsed}
          onToggleSidebar={() => {
            setCollapsed((c) => !c);
          }}
        />
        <main
          ref={scroller}
          className="me-2 mb-2 flex-1 overflow-y-auto rounded-2xl border bg-background shadow-sm"
        >
          <div className="mx-auto flex max-w-3xl flex-col gap-7 px-8 py-7">
            <SetupBanner page={page} navigate={navigate} />
            {page === "hotkey" ? null : <TypingAccess />}
            {saveError === null ? null : (
              <Callout tone="danger" title="Settings were not saved">
                {saveError}
              </Callout>
            )}
            <div
              key={page}
              className="flex animate-in flex-col gap-7 duration-300 fade-in-0 slide-in-from-bottom-2"
            >
              <Page />
            </div>
          </div>
        </main>
      </div>
    </div>
  );
};
