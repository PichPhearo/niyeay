import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Page } from "./Page";

export function VoicePage() {
  const [isAvailable, setIsAvailable] = useState<boolean | null>(null);

  useEffect(() => {
    invoke<boolean>("has_voice").then(setIsAvailable, () => setIsAvailable(false));
  }, []);

  return (
    <Page title="Voice">
      {isAvailable !== null && (
        <div className="flex max-w-prose flex-col gap-3 leading-6">
          <p>
            {isAvailable
              ? "Open the typing box, click the microphone and speak Khmer. Click again to write what you said."
              : "This copy of Niyeay does not contain voice typing yet."}
          </p>
          <p className="text-muted">
            Voice typing works on your computer. Your recordings are never saved or sent.
          </p>
        </div>
      )}
    </Page>
  );
}
