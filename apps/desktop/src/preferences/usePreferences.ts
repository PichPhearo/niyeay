import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";

export type Theme = "system" | "light" | "dark";

/** What the user chose. Keep in step with `preferences.rs`. */
export interface Preferences {
  theme: Theme;
  sounds: boolean;
  /** The keys that open Niyeay, such as `Ctrl+Alt+K`. */
  shortcut: string;
  shortcutTaken: boolean;
  startsWithWindows: boolean;
  canStartWithWindows: boolean;
  /** The `id` of a microphone, or `null` for the one that Windows uses. */
  microphone: string | null;
}

/** The commands that change something, with what they need. */
interface Changes {
  set_theme: { theme: Theme };
  set_sounds: { on: boolean };
  set_shortcut: { shortcut: string };
  set_start_with_windows: { on: boolean };
  set_microphone: { id: string | null };
}

export type Change = keyof Changes;

interface Problem {
  /** The change that failed, or `null` if the preferences cannot be read. */
  change: Change | null;
  message: string;
}

/** The saved preferences, `null` until they are known, and how to change them. */
export function usePreferences() {
  const [preferences, setPreferences] = useState<Preferences | null>(null);
  const [problem, setProblem] = useState<Problem | null>(null);

  useEffect(() => {
    const showProblem = (reason: unknown) => setProblem({ change: null, message: String(reason) });
    const load = () => invoke<Preferences>("preferences").then(setPreferences, showProblem);
    void load();
    // The Task Manager can also change what starts with Windows.
    window.addEventListener("focus", load);
    const stop = listen<Preferences>("preferences-changed", (event) => {
      setPreferences(event.payload);
    });
    stop.catch(showProblem);
    return () => {
      window.removeEventListener("focus", load);
      stop.then((unlisten) => unlisten()).catch(() => undefined);
    };
  }, []);

  /** Returns whether it was saved. The page hears about the new value. */
  const change = useCallback(
    async <C extends Change>(command: C, value: Changes[C]): Promise<boolean> => {
      try {
        setPreferences(await invoke<Preferences>(command, { ...value }));
        setProblem(null);
        return true;
      } catch (reason) {
        setProblem({ change: command, message: String(reason) });
        return false;
      }
    },
    [],
  );

  return { preferences, problem, change };
}
