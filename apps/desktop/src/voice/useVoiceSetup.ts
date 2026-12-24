import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";

export interface Microphone {
  id: string;
  name: string;
  /** Whether Windows uses it when nothing else is chosen. */
  isDefault: boolean;
}

/** Keep in step with `InstallState` in `voice/setup.rs`. */
export interface InstallState {
  stage: "idle" | "downloading" | "stopping" | "unpacking";
  /** Downloaded bytes. */
  done: number;
  /** Why the last try did not work. */
  error: string | null;
}

/** Keep in step with `VoiceSetup` in `voice/mod.rs`. */
export interface VoiceSetup {
  status: "notAvailable" | "notInstalled" | "ready";
  microphones: Microphone[];
  /** How many bytes an installation downloads. */
  downloadSize: number;
  /** How many bytes the installed files need. */
  installedSize: number | null;
  /** The model is in the source code folder, so Niyeay does not remove it. */
  isDevelopment: boolean;
  install: InstallState;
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
    const stops = [
      listen("voice-changed", refresh),
      listen<InstallState>("voice-install", ({ payload }) =>
        setSetup((setup) => setup && { ...setup, install: payload }),
      ),
    ];
    for (const stop of stops) {
      stop.catch((reason: unknown) => setError(String(reason)));
    }
    return () => {
      window.removeEventListener("focus", refresh);
      for (const stop of stops) {
        stop.then((unlisten) => unlisten()).catch(() => undefined);
      }
    };
  }, [refresh]);

  return { setup, error, refresh };
}
