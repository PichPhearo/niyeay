import { useRef } from "react";
import type { PointerEvent } from "react";
import { useTexts } from "../language/LanguageProvider";
import { NiyeaySymbol } from "./NiyeaySymbol";
import type { Corner, Point } from "./useWindowForm";

/** Moving the mouse further than this drags the icon instead of clicking it. */
const DRAG_DISTANCE = 4;

/** Jumps because text was put into another program, or shakes because it was not. */
export type IconMotion = "delivered" | "refused";

const MOTIONS: Record<IconMotion, string> = {
  delivered: "animate-delivered",
  refused: "animate-refused",
};

interface Props {
  /** The typing box is open. A click closes it. */
  isOpen: boolean;
  corner: Corner;
  /** Shows a dot, so that the user does not forget unfinished text. */
  hasText: boolean;
  /** Moves once. */
  motion: IconMotion | null;
  onMotionEnd: () => void;
  /** Opens or closes the typing box. */
  onToggle: () => void;
  /** The user drags the icon, holding it at `grab`. */
  onDrag: (grab: Point) => void;
  /** The user let go of the icon. */
  onDrop: () => void;
  onMenu: () => void;
  /** The mouse is over the icon. The other program still has the focus. */
  onApproach: () => void;
}

/** The icon, in its corner of the window. */
export function FloatingIcon({
  isOpen,
  corner,
  hasText,
  motion,
  onMotionEnd,
  onToggle,
  onDrag,
  onDrop,
  onMenu,
  onApproach,
}: Props) {
  const { t } = useTexts();
  const hasDot = hasText && !isOpen;
  const label = t(isOpen ? "Close Niyeay" : "Open Niyeay");
  const press = useRef<{ at: Point; isDrag: boolean } | null>(null);

  const onPointerMove = ({ clientX, clientY }: PointerEvent) => {
    const { current } = press;
    if (!current) {
      return;
    }
    const { at } = current;
    current.isDrag ||= Math.hypot(clientX - at.x, clientY - at.y) > DRAG_DISTANCE;
    if (current.isDrag) {
      onDrag(at);
    }
  };

  return (
    <button
      type="button"
      aria-label={hasDot ? t("{action}, has unfinished text", { action: label }) : label}
      aria-expanded={isOpen}
      // Keeps the caret in the text.
      onMouseDown={(event) => event.preventDefault()}
      onPointerEnter={onApproach}
      onPointerDown={(event) => {
        if (event.button === 0) {
          // The mouse can be faster than the icon and leave it.
          event.currentTarget.setPointerCapture(event.pointerId);
          press.current = { at: { x: event.clientX, y: event.clientY }, isDrag: false };
        }
      }}
      onPointerMove={onPointerMove}
      onLostPointerCapture={() => {
        if (press.current?.isDrag) {
          onDrop();
        }
        // The click comes right after this, and still needs to know.
        setTimeout(() => (press.current = null));
      }}
      onClick={(event) => {
        // A double click must not open and close at once.
        if (!press.current?.isDrag && event.detail < 2) {
          onToggle();
        }
      }}
      onContextMenu={(event) => {
        event.preventDefault();
        onMenu();
      }}
      className={`fixed z-10 grid size-10 select-none place-items-center rounded-[14px] bg-accent text-on-accent shadow-floating transition-[scale] duration-180 ease-out hover:scale-105 active:scale-95 motion-reduce:animate-none motion-reduce:transition-none ${
        corner.right ? "right-2.5" : "left-2.5"
      } ${corner.bottom ? "bottom-2.5" : "top-2.5"} ${motion ? MOTIONS[motion] : ""}`}
      onAnimationEnd={onMotionEnd}
    >
      <NiyeaySymbol className="size-6.5" />
      {hasDot && (
        <span className="absolute -right-1 -top-1 size-3 rounded-full border-[3px] border-accent bg-on-accent" />
      )}
    </button>
  );
}
