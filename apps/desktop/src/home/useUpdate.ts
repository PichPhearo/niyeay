import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";

/** Keep in step with `UpdateState` in `updates.rs`. */
export interface UpdateState {
  stage: "idle" | "checking" | "downloading" | "installing";
  /** The newer version, if there is one. */
  version: string | null;
  /** The last check found nothing newer. */
  isNewest: boolean;
  /** Downloaded bytes. */
  done: number;
  /** All bytes, if the server says so. */
  size: number | null;
  /** The user chose "Later". */
  isPostponed: boolean;
  /** Why the last try did not work. */
  error: string | null;
}

/** What is known about a newer Niyeay, `null` until it is known. */
export function useUpdate() {
  const [update, setUpdate] = useState<UpdateState | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    const showProblem = (reason: unknown) => setProblem(String(reason));
    invoke<UpdateState>("update_state").then(setUpdate, showProblem);
    const stop = listen<UpdateState>("update-changed", ({ payload }) => setUpdate(payload));
    stop.catch(showProblem);
    return () => {
      stop.then((unlisten) => unlisten()).catch(() => undefined);
    };
  }, []);

  const run = useCallback(async (command: "check_for_update" | "install_update" | "postpone_update") => {
    setProblem(null);
    try {
      await invoke(command);
    } catch (reason) {
      setProblem(String(reason));
    }
  }, []);

  return {
    update,
    error: problem ?? update?.error ?? null,
    check: () => void run("check_for_update"),
    install: () => void run("install_update"),
    postpone: () => void run("postpone_update"),
  };
}
