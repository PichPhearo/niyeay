import { useId, useLayoutEffect, useRef, useState } from "react";
import type { ReactNode } from "react";

/** Free space between the help and the edge of the window, in pixels. */
const EDGE = 12;

interface Props {
  /** For screen readers, for example "How this works". */
  label: string;
  children: ReactNode;
}

/**
 * An exclamation mark in a circle. It shows more help while the mouse is on it, or
 * after a click. If possible it is above, so that it does not hide the control of the
 * setting. It starts at the left of the nearest `relative` element.
 */
export function Help({ label, children }: Props) {
  const helpId = useId();
  const button = useRef<HTMLButtonElement>(null);
  const card = useRef<HTMLDivElement>(null);
  const [isOpen, setIsOpen] = useState(false);
  const [isAbove, setIsAbove] = useState(false);
  const [maxWidth, setMaxWidth] = useState(0);

  // Before it is painted, because only now its height is known.
  useLayoutEffect(() => {
    const mark = button.current?.getBoundingClientRect();
    const height = card.current?.offsetHeight ?? 0;
    if (isOpen && mark) {
      const pageTop = button.current?.closest("main")?.getBoundingClientRect().top ?? 0;
      const fitsAbove = mark.top - pageTop >= height;
      setIsAbove(fitsAbove);
      if (!fitsAbove && mark.bottom + height > window.innerHeight) {
        card.current?.scrollIntoView({ block: "nearest" });
      }
    }
  }, [isOpen]);

  const open = () => {
    const left = button.current?.offsetParent?.getBoundingClientRect().left ?? 0;
    setMaxWidth(window.innerWidth - left - EDGE);
    // Below, until it is measured. Otherwise the page scrolls to its last place.
    setIsAbove(false);
    setIsOpen(true);
  };

  return (
    <span
      onMouseEnter={open}
      onMouseLeave={() => setIsOpen(false)}
      onBlur={() => setIsOpen(false)}
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          setIsOpen(false);
        }
      }}
    >
      <button
        ref={button}
        type="button"
        aria-label={label}
        aria-expanded={isOpen}
        aria-controls={isOpen ? helpId : undefined}
        // The mouse has already opened it. A click with the keyboard has no `detail`.
        onClick={(event) => (event.detail > 0 || !isOpen ? open() : setIsOpen(false))}
        className="grid size-6 place-items-center rounded-full text-muted transition-colors hover:text-ink focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent aria-expanded:text-ink"
      >
        <svg
          viewBox="0 0 16 16"
          className="size-4 fill-none stroke-current stroke-[1.5]"
          strokeLinecap="round"
          aria-hidden="true"
        >
          <circle cx="8" cy="8" r="6.75" />
          <path d="M8 4.75v3.75M8 11.2v.05" />
        </svg>
      </button>
      {isOpen && (
        // The space around the card keeps it open while the mouse moves there.
        <div
          ref={card}
          id={helpId}
          style={{ maxWidth }}
          className={`absolute left-0 z-10 w-max py-1.5 ${
            isAbove ? "bottom-full" : "top-full"
          }`}
        >
          <div
            className={`animate-pop rounded-xl bg-surface p-3 shadow-menu motion-reduce:animate-none ${
              isAbove ? "origin-bottom-left" : "origin-top-left"
            }`}
          >
            {children}
          </div>
        </div>
      )}
    </span>
  );
}
