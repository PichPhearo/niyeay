import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import type { InstallState } from "./useVoiceSetup";

/** Starts and stops the download of voice typing. It runs on if the page closes. */
export function useVoiceDownload(install: InstallState) {
  const [problem, setProblem] = useState<string | null>(null);

  const start = async () => {
    setProblem(null);
    try {
      await invoke("install_voice");
    } catch (reason) {
      setProblem(String(reason));
    }
  };

  return {
    /** Why the last try did not work. */
    error: problem ?? install.error,
    start: () => void start(),
    cancel: () => void invoke("cancel_voice_install"),
  };
}
