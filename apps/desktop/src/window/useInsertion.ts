import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { IS_MAC } from "../system";

interface InsertionInfo {
  /** The title of the window that gets the text. `null` if there is none. */
  target: string | null;
  /** The keys that open Niyeay from any app. Empty until they are known. */
  shortcut: string;
  shortcutTaken: boolean;
}

/** Puts text into the app the user came from. */
export function useInsertion(onOpened: () => void) {
  const [info, setInfo] = useState<InsertionInfo>({
    target: null,
    shortcut: "",
    shortcutTaken: false,
  });
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const showError = (reason: unknown) => setError(String(reason));
    invoke<InsertionInfo>("insertion_info").then(setInfo, showError);
    const stop = listen<InsertionInfo>("insertion-changed", (event) => {
      setInfo(event.payload);
      setError(null);
      onOpened();
    });
    stop.catch(showError);
    return () => {
      stop.then((unlisten) => unlisten()).catch(() => undefined);
    };
  }, [onOpened]);

  /** Returns whether the text was inserted. Otherwise it is only copied. */
  const insert = useCallback(async (text: string): Promise<boolean> => {
    try {
      // On a Mac, the page may only copy during a click or a key press.
      await (IS_MAC ? invoke("copy_text", { text }) : navigator.clipboard.writeText(text));
      await invoke("paste_into_target");
      setError(null);
      return true;
    } catch (reason) {
      setError(String(reason));
      return false;
    }
  }, []);

  const problem = info.shortcutTaken ? `Another app already uses ${info.shortcut}.` : null;
  return { target: info.target, insert, error: error ?? problem };
}
