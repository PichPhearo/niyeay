import { getCurrentWindow } from "@tauri-apps/api/window";
import type { ReactNode } from "react";
import { useTexts } from "../language/LanguageProvider";
import { useMaximized } from "./useMaximized";

interface ButtonProps {
  label: string;
  isClose?: boolean;
  onClick: () => void;
  /** Lines in a square of 16. */
  children: ReactNode;
}

/**
 * The whole height reacts, so that the corner of the screen closes a maximized
 * window. Only the square inside is drawn. As in other programs, Tab skips these
 * buttons. Alt+F4 and the Windows key with the arrows do the same.
 */
function WindowButton({ label, isClose = false, onClick, children }: ButtonProps) {
  return (
    <button
      type="button"
      tabIndex={-1}
      aria-label={label}
      title={label}
      onClick={onClick}
      className="group grid h-full w-10 place-items-center text-muted last:w-11 last:pr-1"
    >
      <span
        className={`grid size-8 place-items-center rounded-lg transition-colors ${
          isClose
            ? "group-hover:bg-accent group-hover:text-on-accent group-active:opacity-80"
            : "group-hover:bg-accent-soft group-hover:text-ink group-active:opacity-70"
        }`}
      >
        <svg
          viewBox="0 0 16 16"
          className="size-4 fill-none stroke-current stroke-[1.5]"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          {children}
        </svg>
      </span>
    </button>
  );
}

/**
 * The top of the main window, in place of the bar of Windows. It moves the window,
 * and a double click makes it large. `children` is shown on the left.
 */
export function WindowBar({ children }: { children?: ReactNode }) {
  const { t } = useTexts();
  const isMaximized = useMaximized();
  const act = (action: "minimize" | "toggleMaximize" | "close") => () => {
    getCurrentWindow()
      [action]()
      .catch((reason: unknown) => console.error(`The window did not react: ${String(reason)}`));
  };

  return (
    <div data-tauri-drag-region className="flex h-11 shrink-0 select-none items-center">
      {/* A click on the name also moves the window. */}
      <div className="pointer-events-none min-w-0 flex-1">{children}</div>
      <div className="flex h-full">
        <WindowButton label={t("Minimize")} onClick={act("minimize")}>
          <path d="M4 8.5h8" />
        </WindowButton>
        <WindowButton
          label={t(isMaximized ? "Restore" : "Maximize")}
          onClick={act("toggleMaximize")}
        >
          {isMaximized ? (
            <>
              <rect x="3.5" y="5.5" width="7" height="7" rx="1.5" />
              <path d="M6 3.5h4.5a2 2 0 0 1 2 2V10" />
            </>
          ) : (
            <rect x="4" y="4" width="8" height="8" rx="1.75" />
          )}
        </WindowButton>
        <WindowButton label={t("Close")} isClose onClick={act("close")}>
          <path d="m4.5 4.5 7 7M11.5 4.5l-7 7" />
        </WindowButton>
      </div>
    </div>
  );
}
