import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import type { ReactNode } from "react";
import { framesOf } from "./steps";
import type { Spot, Step } from "./steps";

/** How long the picture takes to disappear before the film starts again. */
const FADE_MILLISECONDS = 250;
/** Where the mouse comes from, in the middle of the scene. */
const MOUSE_START = { x: 230, y: 210 };

interface Props<Scene> {
  title: string;
  text: ReactNode;
  /** What is visible before the first step. */
  first: Scene;
  steps: Step<Scene>[];
  /** The step that explains the most. It is all that people see who turned animations off. */
  still: number;
  children: (scene: Scene) => ReactNode;
}

/** Plays a small film again and again, with a few words about it. */
export function Film<Scene extends object>({
  title,
  text,
  first,
  steps,
  still,
  children,
}: Props<Scene>) {
  const frames = useMemo(() => framesOf(first, steps), [first, steps]);
  const [isStill] = useState(() => matchMedia("(prefers-reduced-motion: reduce)").matches);
  const [{ round, position }, setTime] = useState({ round: 0, position: isStill ? still : 0 });
  const frame = frames[position];
  const isOver = frame === undefined;

  useEffect(() => {
    if (isStill) {
      return;
    }
    const timer = setTimeout(
      () =>
        setTime(isOver ? { round: round + 1, position: 0 } : { round, position: position + 1 }),
      frame?.milliseconds ?? FADE_MILLISECONDS,
    );
    return () => clearTimeout(timer);
  }, [isStill, isOver, frame, round, position]);

  const shown = frame ?? frames[frames.length - 1];
  return (
    // In a small window, the words are beside the film.
    <figure className="w-[285px] max-[870px]:flex max-[870px]:w-auto max-[870px]:gap-3">
      <div
        aria-hidden="true"
        inert
        data-film={position}
        className="h-[211px] w-[285px] shrink-0 select-none overflow-hidden rounded-lg bg-page ring-1 ring-line max-[870px]:h-[150px] max-[870px]:w-[202px]"
      >
        {/* Real parts of Niyeay, only smaller. A new round starts without moving back. */}
        <div
          key={round}
          className={`relative h-85 w-115 origin-top-left scale-62 animate-fade text-sm text-ink transition-opacity duration-250 motion-reduce:animate-none max-[870px]:scale-44 ${
            isOver ? "opacity-0" : ""
          }`}
        >
          {shown && children(shown.scene)}
          {shown?.mouse && <Mouse spot={shown.mouse} isClick={shown.isClick} />}
        </div>
      </div>
      <figcaption className="mt-2 text-xs text-muted max-[870px]:mt-0 max-[870px]:w-32">
        <strong className="block text-[13px] font-medium text-ink">{title}</strong>
        {text}
      </figcaption>
    </figure>
  );
}

/** The place in the scene, without the effect of `scale` and `translate`. */
function placeOf(element: HTMLElement, scene: Element | null, edge: Spot["edge"]) {
  let x = edge === "start" ? 0 : edge === "end" ? element.offsetWidth : element.offsetWidth / 2;
  let y = element.offsetHeight / 2;
  for (
    let part: HTMLElement | null = element;
    part && part !== scene;
    part = part.offsetParent as HTMLElement | null
  ) {
    x += part.offsetLeft;
    y += part.offsetTop;
  }
  return { x, y };
}

/** Moves to things by measuring where they are, so it is always exactly on them. */
function Mouse({ spot, isClick }: { spot: Spot; isClick: boolean }) {
  const mouse = useRef<HTMLDivElement>(null);
  const [place, setPlace] = useState(MOUSE_START);

  useLayoutEffect(() => {
    const scene = mouse.current?.parentElement ?? null;
    const target = scene?.querySelector<HTMLElement>(spot.on);
    if (target) {
      setPlace(placeOf(target, scene, spot.edge));
    }
  }, [spot]);

  return (
    <div
      ref={mouse}
      data-mouse
      style={{ transform: `translate(${place.x}px, ${place.y}px)` }}
      className="absolute left-0 top-0 z-20 transition-transform duration-600 ease-film motion-reduce:transition-none"
    >
      <span
        className={`absolute -left-4 -top-4 size-8 rounded-full bg-ink/20 transition duration-150 ease-out motion-reduce:transition-none ${
          isClick ? "" : "scale-50 opacity-0"
        }`}
      />
      <svg
        viewBox="0 0 16 16"
        className={`absolute size-7 overflow-visible transition-[scale] duration-150 ease-out motion-reduce:transition-none ${
          spot.isText ? "-left-3.5 -top-3.5" : "-left-0.5 -top-0.5 origin-top-left"
        } ${isClick ? "scale-85" : ""}`}
      >
        {spot.isText ? (
          <path
            d="M5.5 2.5c1.5 0 2.5.5 2.5 1.5 0-1 1-1.5 2.5-1.5M5.5 13.5c1.5 0 2.5-.5 2.5-1.5 0 1 1 1.5 2.5 1.5M8 4v8"
            className="fill-none stroke-ink"
            strokeLinecap="round"
          />
        ) : (
          <path
            d="M1 1v11.5l3-2.8 2 4.6 2.2-1-2-4.5h4.1z"
            className="fill-ink stroke-surface"
            strokeLinejoin="round"
          />
        )}
      </svg>
    </div>
  );
}
