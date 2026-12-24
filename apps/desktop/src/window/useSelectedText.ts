import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";
import type { TextPart } from "../typing/engine";

/** Calls `onText` with a converted selection from another app, once the box is open. */
export function useSelectedText(isBoxShown: boolean, onText: (parts: TextPart[]) => void) {
  const [parts, setParts] = useState<TextPart[] | null>(null);
  const show = useRef(onText);
  show.current = onText;

  useEffect(() => {
    const stop = listen<TextPart[]>("text-selected", (event) => setParts(event.payload));
    stop.catch((reason: unknown) => console.error("Selected text cannot be shown:", reason));
    return () => {
      stop.then((unlisten) => unlisten()).catch(() => undefined);
    };
  }, []);

  useEffect(() => {
    // Hidden text cannot be edited.
    if (parts && isBoxShown) {
      setParts(null);
      show.current(parts);
    }
  }, [parts, isBoxShown]);

  return { isWaiting: parts !== null };
}
