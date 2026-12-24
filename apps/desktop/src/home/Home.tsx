import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { AboutPage } from "./AboutPage";
import { GeneralPage } from "./GeneralPage";
import { MyWordsPage } from "./MyWordsPage";
import { Sidebar } from "./Sidebar";
import type { PageName } from "./Sidebar";
import { VoicePage } from "./VoicePage";

const PAGES = {
  general: GeneralPage,
  words: MyWordsPage,
  voice: VoicePage,
  about: AboutPage,
} satisfies Record<PageName, () => React.ReactNode>;

/** The main window: settings and the user's own words. */
export function Home() {
  const [page, setPage] = useState<PageName>("general");
  const Page = PAGES[page];

  useEffect(() => {
    // The item "Settings" of the tray menu.
    const stop = listen("show-settings", () => setPage("general"));
    return () => {
      stop.then((unlisten) => unlisten()).catch(() => undefined);
    };
  }, []);

  return (
    <div className="flex h-screen bg-page text-sm text-ink">
      <Sidebar page={page} onSelect={setPage} />
      <main
        key={page}
        className="min-w-0 flex-1 animate-fade overflow-y-auto border-l border-line bg-surface motion-reduce:animate-none"
      >
        <Page />
      </main>
    </div>
  );
}
