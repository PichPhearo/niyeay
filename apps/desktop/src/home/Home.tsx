import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { usePreferences } from "../preferences/usePreferences";
import { ReportDialog } from "../report/ReportDialog";
import { WelcomeDialog } from "../welcome/WelcomeDialog";
import { NiyeaySymbol } from "../window/NiyeaySymbol";
import { AboutPage } from "./AboutPage";
import { GeneralPage } from "./GeneralPage";
import { MyWordsPage } from "./MyWordsPage";
import { Sidebar } from "./Sidebar";
import type { PageName } from "./Sidebar";
import { TypingPage } from "./TypingPage";
import { UpdateNotice } from "./UpdateNotice";
import { VoicePage } from "./VoicePage";
import { WindowBar } from "./WindowBar";

const PAGES = {
  general: GeneralPage,
  typing: TypingPage,
  words: MyWordsPage,
  voice: VoicePage,
  about: AboutPage,
} satisfies Record<PageName, () => React.ReactNode>;

/** The main window: settings and the user's own words. */
export function Home() {
  const [page, setPage] = useState<PageName>("general");
  const Page = PAGES[page];
  const { preferences, change } = usePreferences();
  // If it cannot be saved, the guide comes back next time, but not before.
  const [isDismissed, setIsDismissed] = useState(false);
  const isGuideShown = preferences !== null && !preferences.welcomed && !isDismissed;
  // `home_window.rs` adds this to the address of a new window.
  const [isReporting, setIsReporting] = useState(location.hash === "#report");

  useEffect(() => {
    const stops = [
      // The item "Settings" of the tray menu.
      listen("show-settings", () => setPage("general")),
      // The item "Report a wrong word" of the icon.
      listen("show-report", () => setIsReporting(true)),
    ];
    return () => {
      for (const stop of stops) {
        stop.then((unlisten) => unlisten()).catch(() => undefined);
      }
    };
  }, []);

  return (
    <div className="flex h-screen flex-col bg-page text-sm text-ink">
      <WindowBar>
        <div className="flex items-center gap-2.5 pl-4.5 sm:pl-5">
          <NiyeaySymbol className="size-5 shrink-0" />
          <span className="font-semibold">Niyeay</span>
        </div>
      </WindowBar>
      <div className="flex min-h-0 flex-1">
        <Sidebar page={page} onSelect={setPage} />
        <div className="relative min-w-0 flex-1 overflow-hidden rounded-tl-2xl border-l border-t border-line bg-surface">
          <UpdateNotice />
          <main
            key={page}
            // The hidden texts for screen readers would otherwise make the window scroll.
            // The end of the page can be scrolled out from under the notification.
            className="relative h-full animate-fade overflow-y-auto motion-reduce:animate-none peer-data-shown:pb-36"
          >
            <Page />
          </main>
        </div>
      </div>
      {preferences && isGuideShown && (
        <WelcomeDialog
          preferences={preferences}
          onLanguage={(language) => void change("set_language", { language })}
          onClose={async () => setIsDismissed(!(await change("set_welcomed", { on: true })))}
        />
      )}
      {/* New users see the guide first. */}
      {preferences && !isGuideShown && isReporting && (
        <ReportDialog onClose={() => setIsReporting(false)} />
      )}
    </div>
  );
}
