import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";

/** Whether the window fills the screen. Windows can also do that without our button. */
export function useMaximized(): boolean {
  const [isMaximized, setIsMaximized] = useState(false);

  useEffect(() => {
    const current = getCurrentWindow();
    const check = () => {
      current.isMaximized().then(setIsMaximized, () => undefined);
    };
    check();
    const stop = current.onResized(check);
    return () => {
      stop.then((unlisten) => unlisten()).catch(() => undefined);
    };
  }, []);

  return isMaximized;
}
