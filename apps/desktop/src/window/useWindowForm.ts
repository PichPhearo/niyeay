import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";

/** Time for the shrinking animation. Keep in step with `duration-*` in the page. */
const SHRINK_MS = 180;

/** `box` is the small typing box that opens from the floating icon. */
export type WindowForm = "icon" | "box";

/** The corner of the box where the icon is. */
export interface Corner {
  right: boolean;
  bottom: boolean;
}

interface WindowState {
  form: WindowForm;
  corner: Corner;
}

export interface Point {
  x: number;
  y: number;
}

type Command =
  | "open_home"
  | "open_report"
  | "open_box"
  | "close_box"
  | "show_icon"
  | "drag_box"
  | "drop_icon"
  | "hide_window"
  | "remember_program";

/** The form of the window, `null` until it is known, and how to change it. */
export function useWindowForm() {
  const [state, setState] = useState<WindowState | null>(null);
  const [isShrinking, setIsShrinking] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const run = useCallback((command: Command) => {
    invoke(command).catch((reason: unknown) => setError(String(reason)));
  }, []);

  useEffect(() => {
    const showError = (reason: unknown) => setError(String(reason));
    // The window keeps its form when the page reloads.
    invoke<WindowState>("window_state").then(setState, showError);
    const listeners = [
      listen<WindowState>("window-changed", (event) => {
        setState(event.payload);
        setIsShrinking(false);
        setError(null);
      }),
      listen("window-shrinking", () => setIsShrinking(true)),
    ];
    listeners.forEach((listener) => listener.catch(showError));
    return () => {
      listeners.forEach((listener) => {
        listener.then((unlisten) => unlisten()).catch(() => undefined);
      });
    };
  }, []);

  // The window must be as large as the page needs. Windows can enlarge the page
  // more than the window, with its setting "Text size".
  useEffect(() => {
    const report = () => {
      invoke("set_page_scale", { scale: devicePixelRatio }).catch((reason: unknown) =>
        setError(String(reason)),
      );
    };
    report();
    // This also comes when only the scale changes.
    window.addEventListener("resize", report);
    return () => window.removeEventListener("resize", report);
  }, []);

  useEffect(() => {
    if (!isShrinking) {
      return;
    }
    const isStill = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const timer = setTimeout(() => run("show_icon"), isStill ? 0 : SHRINK_MS);
    // Opening the box again in the meantime cancels it.
    return () => clearTimeout(timer);
  }, [isShrinking, run]);

  /** Moves the icon to the mouse. `grab` is the point that the user holds. */
  const moveIcon = useCallback((grab: Point) => {
    invoke("move_icon", { grab }).catch((reason: unknown) => setError(String(reason)));
  }, []);

  return {
    form: state?.form ?? null,
    corner: state?.corner ?? { right: true, bottom: true },
    isShrinking,
    run,
    moveIcon,
    error,
  };
}
