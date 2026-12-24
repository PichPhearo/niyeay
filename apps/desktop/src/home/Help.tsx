import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import type { ReactNode, RefObject } from "react";
import { useTexts } from "../language/LanguageProvider";

/** Free space between the help and the edge of the window, in pixels. */
const EDGE = 12;
/** A mouse that only passes by does not open the help. */
const HOVER_MILLISECONDS = 120;

interface Props {
  /** What it explains. */
  topic: string;
  /** One or two films. */
  children: ReactNode;
}

/**
 * An exclamation mark in a circle. It shows more help while the mouse is on it, or
 * after a click. If possible it is above, so that it does not hide the control of the
 * setting. It starts at the left of the nearest `relative` element.
 */
export function Help({ topic, children }: Props) {
  const { t } = useTexts();
  const helpId = useId();
  const button = useRef<HTMLButtonElement>(null);
  const [isOpen, setIsOpen] = useState(false);
  const hover = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(hover.current), []);

  return (
    <span
      onMouseEnter={() => {
        hover.current = setTimeout(() => setIsOpen(true), HOVER_MILLISECONDS);
      }}
      onMouseLeave={() => {
        clearTimeout(hover.current);
        setIsOpen(false);
      }}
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
        aria-label={t("How it works: {topic}", { topic })}
        aria-expanded={isOpen}
        aria-controls={isOpen ? helpId : undefined}
        // The mouse has already opened it. A click with the keyboard has no `detail`.
        onClick={(event) => setIsOpen(event.detail > 0 || !isOpen)}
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
        <Card id={helpId} button={button}>
          {children}
        </Card>
      )}
    </span>
  );
}

interface CardProps {
  id: string;
  /** The card opens beside it. */
  button: RefObject<HTMLButtonElement | null>;
  children: ReactNode;
}

/** Finds its place once, each time it opens. */
function Card({ id, button, children }: CardProps) {
  const card = useRef<HTMLDivElement>(null);
  const [{ isAbove, maxWidth }, setPlace] = useState({ isAbove: false, maxWidth: 0 });

  // Before it is painted. Its height depends on its width, so the width comes first.
  useLayoutEffect(() => {
    const mark = button.current?.getBoundingClientRect();
    const element = card.current;
    if (!mark || !element) {
      return;
    }
    const width = window.innerWidth - element.getBoundingClientRect().left - EDGE;
    element.style.maxWidth = `${width}px`;
    const height = element.offsetHeight;
    const pageTop = button.current?.closest("main")?.getBoundingClientRect().top ?? 0;
    const fitsAbove = mark.top - pageTop >= height;
    setPlace({ isAbove: fitsAbove, maxWidth: width });
    if (!fitsAbove && mark.bottom + height > window.innerHeight) {
      element.scrollIntoView({ block: "nearest" });
    }
  }, [button]);

  return (
    // The space around the card keeps it open while the mouse moves there.
    <div
      ref={card}
      id={id}
      style={{ maxWidth }}
      className={`absolute left-0 z-10 w-max py-1.5 ${isAbove ? "bottom-full" : "top-full"}`}
    >
      <div
        className={`flex animate-pop gap-3 rounded-xl bg-surface p-3 shadow-menu motion-reduce:animate-none max-[870px]:flex-col ${
          isAbove ? "origin-bottom-left" : "origin-top-left"
        }`}
      >
        {children}
      </div>
    </div>
  );
}
