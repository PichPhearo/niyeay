import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import type { IconMotion } from "./FloatingIcon";

/** How the icon shows whether the selection in another app was converted. */
export function useSelectionResult() {
  const [motion, setMotion] = useState<IconMotion | null>(null);

  useEffect(() => {
    const stop = listen<boolean>("selection-converted", (event) => {
      setMotion(event.payload ? "delivered" : "refused");
    });
    // Without it, only the movement of the icon is missing.
    stop.catch(() => undefined);
    return () => {
      stop.then((unlisten) => unlisten()).catch(() => undefined);
    };
  }, []);

  return { motion, clear: useCallback(() => setMotion(null), []) };
}
