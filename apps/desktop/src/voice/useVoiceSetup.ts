import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";

export interface Microphone {
  id: string;
  name: string;
  /** Whether Windows uses it when nothing else is chosen. */
  isDefault: boolean;
}

/** Keep in step with `VoiceSetup` in `voice/mod.rs`. */
export interface VoiceSetup {
  status: "notIncluded" | "modelMissing" | "ready";
  microphones: Microphone[];
}

/** What voice typing can use now, `null` until it is known. */
export function useVoiceSetup() {
  const [setup, setSetup] = useState<VoiceSetup | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(() => {
    invoke<VoiceSetup>("voice_setup").then(
      (current) => {
        setSetup(current);
        setError(null);
      },
      (reason: unknown) => setError(String(reason)),
    );
  }, []);

  useEffect(() => {
    refresh();
    // A microphone may have been plugged in.
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  }, [refresh]);

  return { setup, error, refresh };
}
