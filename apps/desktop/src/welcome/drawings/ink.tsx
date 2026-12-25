import { useId } from "react";
import type { ReactNode } from "react";

/**
 * The pen of the drawings. They have the same style as those of the website, in
 * `niyeay-website/src/drawings`: one thick line, black and white, no greys.
 */
export const INK = "#141414";
const LINE = 4;

/** The size of every scene. */
const WIDTH = 560;
const HEIGHT = 224;

/** A picture for one step of the guide. Screen readers skip it. */
export function Scene({ children }: { children: ReactNode }) {
  return (
    <svg
      viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
      aria-hidden="true"
      className="size-full select-none"
      fill="white"
      stroke={INK}
      strokeWidth={LINE}
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {children}
    </svg>
  );
}

interface TubeProps {
  d: string;
  /** How thick it is, without its outline. */
  width: number;
  fill?: string;
  outline?: string;
}

/** An arm or a leg: a thick line with an outline. */
export function Tube({ d, width, fill = "white", outline = INK }: TubeProps) {
  return (
    <g fill="none">
      <path d={d} stroke={outline} strokeWidth={width + LINE * 2} />
      <path d={d} stroke={fill} strokeWidth={width} />
    </g>
  );
}

/** A shape with the checks of a krama, the Cambodian scarf. */
export function Krama({ d }: { d: string }) {
  const id = useId();
  return (
    <>
      <pattern id={id} width="10" height="10" patternUnits="userSpaceOnUse">
        <rect width="10" height="10" fill="white" stroke="none" />
        <path d="M0 0h5v10H0zM5 0h5v5H5z" fill={INK} fillOpacity="0.45" stroke="none" />
        <path d="M0 0h5v5H0z" fill={INK} stroke="none" />
      </pattern>
      <path d={d} fill={`url(#${id})`} />
    </>
  );
}

interface WordsProps {
  x: number;
  y: number;
  size?: number;
  isKhmer?: boolean;
  fill?: string;
  children: string;
}

/** Text in a drawing, around the middle of `x`. */
export function Words({ x, y, size = 30, isKhmer = false, fill = INK, children }: WordsProps) {
  return (
    <text
      x={x}
      y={y}
      textAnchor="middle"
      lang={isKhmer ? "km" : "en"}
      fontSize={size}
      fill={fill}
      stroke="none"
      className={`font-semibold ${isKhmer ? "font-khmer" : "font-sans"}`}
    >
      {children}
    </text>
  );
}
