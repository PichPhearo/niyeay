import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import type { Language } from "../language/texts";

export type Theme = "system" | "light" | "dark";

/** What the user chose. Keep in step with `preferences.rs`. */
export interface Preferences {
  language: Language;
  theme: Theme;
  sounds: boolean;
  /** The keys that open Niyeay, such as `Ctrl+Alt+K`. */
  shortcut: string;
  shortcutTaken: boolean;
  startsWithWindows: boolean;
  canStartWithWindows: boolean;
  /** The `id` of a microphone, or `null` for the one that Windows uses. */
  microphone: string | null;
  /** The keys for speaking. Empty without voice typing. */
  talkShortcut: string;
  talkShortcutTaken: boolean;
  /** Listen while the keys are held. Otherwise they start and stop it. */
  holdToTalk: boolean;
  /** Put words that the user picked before first. */
  rememberPicks: boolean;
  /** Offer ១២៣ before 123. */
  khmerNumbers: boolean;
  /** A small AI model helps to choose the words of a sentence. */
  sentenceModel: boolean;
  /** Get words that were corrected for everybody once a day. */
  useCorrections: boolean;
  /** False if selected text cannot be converted on this system yet. */
  canConvert: boolean;
  /** The keys that convert the selected text. */
  convertShortcut: string;
  convertShortcutTaken: boolean;
  /** Show the converted selection in the typing box first. */
  convertInBox: boolean;
  /** The user has seen the guide for new users, or skipped it. */
  welcomed: boolean;
  /** Look for a newer version once a day. */
  checkUpdates: boolean;
  /** False if this copy of Niyeay cannot update itself. */
  canUpdate: boolean;
}

/** The commands that change something, with what they need. */
interface Changes {
  set_language: { language: Language };
  set_theme: { theme: Theme };
  set_sounds: { on: boolean };
  set_shortcut: { shortcut: string };
  set_start_with_windows: { on: boolean };
  set_microphone: { id: string | null };
  set_talk_shortcut: { shortcut: string };
  set_hold_to_talk: { on: boolean };
  set_remember_picks: { on: boolean };
  set_khmer_numbers: { on: boolean };
  set_sentence_model: { on: boolean };
  set_use_corrections: { on: boolean };
  set_convert_shortcut: { shortcut: string };
  set_convert_in_box: { on: boolean };
  set_welcomed: { on: boolean };
  set_check_updates: { on: boolean };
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
