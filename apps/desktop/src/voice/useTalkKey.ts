import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";
import type { TalkRequest } from "./useVoice";

/** Calls `onRequest` when the user presses or releases the talk shortcut. */
export function useTalkKey(onRequest: (request: TalkRequest) => void) {
  useEffect(() => {
    const stop = listen<TalkRequest>("talk-key", (event) => onRequest(event.payload));
    stop.catch((reason: unknown) => console.error("The talk shortcut does not work:", reason));
    return () => {
      stop.then((unlisten) => unlisten()).catch(() => undefined);
    };
  }, [onRequest]);
}
