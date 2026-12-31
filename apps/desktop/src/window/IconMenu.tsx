import { useLayoutEffect, useRef } from "react";
import type { KeyboardEvent, ReactNode } from "react";
import { useTexts } from "../language/LanguageProvider";
import type { Corner } from "./useWindowForm";

/** Where the icon is: the menu grows from there. */
const ORIGIN = [
  ["origin-top-left", "origin-top-right"],
  ["origin-bottom-left", "origin-bottom-right"],
];

interface Props {
  isShown: boolean;
  corner: Corner;
  /** A newer Niyeay, which the main window offers. */
  newVersion: string | null;
  /** Opens the main window. */
  onOpen: () => void;
  /** Opens the main window with the form for a wrong word. */
  onReport: () => void;
  onHide: () => void;
  onClose: () => void;
}

/** The menu of the floating icon. It opens beside the icon. */
export function IconMenu({ isShown, corner, newVersion, onOpen, onReport, onHide, onClose }: Props) {
  const { t } = useTexts();
  const menu = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    if (isShown) {
      menu.current?.focus();
    }
  }, [isShown]);

  const onKeyDown = (event: KeyboardEvent) => {
    const items = [...(menu.current?.querySelectorAll("button") ?? [])];
    const current = items.findIndex((item) => item === document.activeElement);
    if (event.key === "Escape" || event.key === "Tab") {
      onClose();
    } else if (event.key === "ArrowDown") {
      items[(current + 1) % items.length]?.focus();
    } else if (event.key === "ArrowUp") {
      items[(current <= 0 ? items.length : current) - 1]?.focus();
    } else {
      return;
    }
    event.preventDefault();
  };

  return (
    <>
      {/* A click beside the menu closes it. */}
      {isShown && (
        <div
          className="fixed inset-0 z-20"
          onPointerDown={onClose}
          onContextMenu={(event) => event.preventDefault()}
        />
      )}
      <div
        ref={menu}
        role="menu"
        aria-label="Niyeay"
        tabIndex={-1}
        onKeyDown={onKeyDown}
        onContextMenu={(event) => event.preventDefault()}
        className={`fixed z-30 flex w-52 select-none flex-col rounded-2xl bg-surface p-1.5 shadow-floating outline-none motion-reduce:transition-none ${
          corner.right ? "right-2.5" : "left-2.5"
        } ${corner.bottom ? "bottom-15" : "top-15"} ${ORIGIN[Number(corner.bottom)][Number(corner.right)]} ${
          isShown
            ? "transition-[scale,opacity] duration-150 ease-grow"
            : "invisible scale-90 opacity-0 transition-[scale,opacity,visibility] duration-100"
        }`}
      >
        {newVersion && (
          <Item label={t("Update to {version}", { version: newVersion })} onClick={onOpen}>
            <path d="M8 5v5.5M5.75 8.5 8 10.75l2.25-2.25M8 14A6 6 0 1 0 8 2a6 6 0 0 0 0 12Z" />
          </Item>
        )}
        <Item label={t("Open Niyeay")} onClick={onOpen}>
          <path d="M4 3h8a1.5 1.5 0 0 1 1.5 1.5v7A1.5 1.5 0 0 1 12 13H4a1.5 1.5 0 0 1-1.5-1.5v-7A1.5 1.5 0 0 1 4 3ZM6 3v10" />
        </Item>
        <Item label={t("Report a wrong word")} onClick={onReport}>
          <path d="M4 14V2.75M4 3.25h8L10.25 6.5 12 9.75H4" />
        </Item>
        <Item label={t("Hide to tray")} onClick={onHide}>
          <path d="M8 3v6M5.25 6.5 8 9.25l2.75-2.75M3 12.75h10" />
        </Item>
      </div>
    </>
  );
}

interface ItemProps {
  label: string;
  onClick: () => void;
  children: ReactNode;
}

function Item({ label, onClick, children }: ItemProps) {
  return (
    <button
      type="button"
      role="menuitem"
      tabIndex={-1}
      onClick={onClick}
      className="flex h-9 items-center gap-2.5 rounded-[10px] px-2.5 text-left text-[13px] text-ink outline-none hover:bg-hover focus:bg-hover active:bg-accent-soft"
    >
      <svg
        viewBox="0 0 16 16"
        className="size-4 fill-none stroke-current stroke-[1.5] text-muted"
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
      >
        {children}
      </svg>
      {label}
    </button>
  );
}
