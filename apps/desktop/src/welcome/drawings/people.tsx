import { INK, Krama, Tube } from "./ink";

type Hair = "bob" | "bun" | "short";

const HAIR: Record<Hair, string> = {
  bob: "M31-14C35-50-6-60-29-41c-19 16-15 54-11 74 8 9 23 8 27-2-6-13-7-28-1-42 14-4 27-11 33-22 2 9 6 15 12 19Z",
  bun: "M31-14C35-50-6-58-28-40c-13 11-14 27-9 41l9 2c1-6 4-11 8-15 16-2 32-9 38-21 3 8 7 15 13 19Z",
  short: "M-29 3c-13-31 3-55 27-55 6-6 40-5 36 35-6-4-9-8-11-13-9 6-24 8-35 6-6 5-7 12-9 20Z",
};

interface HeadProps {
  x: number;
  y: number;
  hair: Hair;
  isTalking?: boolean;
  hasGlasses?: boolean;
}

/** A face that looks a little to the right. Its middle is at `x`, `y`. */
function Head({ x, y, hair, isTalking = false, hasGlasses = false }: HeadProps) {
  return (
    <g transform={`translate(${x} ${y})`}>
      {hair === "bun" && <circle cx="-31" cy="-44" r="14" fill={INK} />}
      <path d="M-26-20C-27-45 26-46 28-18c1 8 4 14 2 23C28 26 17 37 3 37c-17 0-29-14-29-35Z" />
      <path d="M-25-2c-9-4-14 3-11 10 2 6 9 8 13 4" />
      <path d={HAIR[hair]} fill={INK} />
      <g className="origin-[13px_-1px] animate-blink motion-reduce:animate-none" fill={INK} stroke="none">
        <ellipse cx="5" cy="-1" rx="2.8" ry="4" />
        <ellipse cx="22" cy="-1" rx="2.8" ry="4" />
      </g>
      <g fill="none" strokeWidth="3">
        <path d="M-1-13q5-5 11-2M19-15q5-3 9 1" />
        <path d="M15 1q7 9-1 10" />
        {!isTalking && <path d="M4 20q8 8 17-1" />}
        {hasGlasses && (
          <>
            <circle cx="5" cy="0" r="9.5" />
            <circle cx="23.5" cy="0" r="8.5" />
            <path d="M-4.5-1-24-4" />
          </>
        )}
      </g>
      {isTalking && <path d="M6 18q9-3 16-1-1 13-9 13-7-1-7-12Z" fill={INK} strokeWidth="3" />}
    </g>
  );
}

/** Head and shoulders. 134 wide and 156 high, with the ground at the bottom. */
export function Person({ hair, isTalking, hasKrama = false }: Omit<HeadProps, "x" | "y"> & { hasKrama?: boolean }) {
  return (
    <>
      <path d="M8 158c0-34 14-49 42-52h26c28 3 42 18 44 52Z" fill={INK} />
      <Tube d="M60 88 61 106" width={16} />
      {hasKrama ? (
        <Krama d="M37 104c10 14 42 14 52-1 5-10-5-17-13-12-10 5-19 4-27-1-11-2-17 6-12 14ZM42 108l-8 40 18 4 7-38Z" />
      ) : (
        <path d="M42 107c10 14 40 14 50 0" />
      )}
      <Head x={64} y={54} hair={hair} isTalking={isTalking} />
    </>
  );
}

/** Like `Person`, but with one hand in the air that waves. */
export function Waving() {
  return (
    <>
      <g className="origin-[112px_128px] animate-wave motion-reduce:animate-none">
        <Tube d="M112 132Q142 118 140 72" width={18} fill={INK} />
        <path d="M130 66q-6-12-3-20 4-4 7 2l1-14q3-5 7 0l1 12 4-11q5-2 6 3l-2 14 5-5q6 0 3 6l-9 17q-9 6-20-4Z" />
      </g>
      <Person hair="bob" hasKrama />
    </>
  );
}

/** He works at a desk. 350 wide and 224 high, with the feet of the desk below. */
export function AtDesk() {
  return (
    <>
      <path d="M58 260 66 200M322 260l-8-60" />
      <path d="M78 200c-10-34-12-66 0-84 16-16 60-16 76 2 10 26 8 54 6 82Z" fill={INK} />
      <Tube d="M110 78 112 104" width={17} />
      <path d="M94 103q18 14 38 0" />
      <Head x={116} y={46} hair="short" hasGlasses />
      <Tube d="M90 126Q74 158 96 172" width={26} fill={INK} outline="white" />
      <g className="animate-tap motion-reduce:animate-none">
        <Tube d="M102 175Q140 190 192 178" width={15} />
        <path d="M186 170q11-7 19 0 9 0 9 7-11 9-24 8Z" />
      </g>
      <path
        d="M176 186h78l25-70q2-5 7-4 4 2 2 7l-27 73q-2 5-8 5h-77q-6-1-5-6 1-5 5-5Z"
        fill={INK}
        strokeWidth="2"
      />
      <path d="M0 200h350" strokeWidth="6" />
    </>
  );
}

/** She sits on an edge, which is 174 below the top, and types. */
export function Sitting() {
  return (
    <>
      <Tube d="M92 162 140 164Q154 166 152 184L146 234" width={24} fill={INK} />
      <path d="M137 236h17q15 7 17 15 0 5-6 5h-29q-4-10 1-20Z" />
      <path d="M72 122c6-13 50-15 58 0 5 16 4 36 2 53H70c-4-18-4-36 2-53Z" />
      <Tube d="M84 163 160 162Q176 163 175 182L171 240" width={24} fill={INK} outline="white" />
      <path d="M161 242h18q17 7 19 16 0 5-6 5h-32q-4-11 1-21Z" />
      <Tube d="M102 88 100 110" width={15} />
      <Krama d="M80 118 70 158l18 5 8-42ZM72 112c10 14 46 14 56-1 5-10-5-17-14-12-10 5-22 4-30-1-11-2-17 6-12 14Z" />
      <Head x={106} y={56} hair="bun" />
      <path
        d="M124 146h58q4 0 3-4l15-42q2-5 6-4 4 2 2 6l-17 46q-2 5-8 5h-59q-5-1-4-4 1-3 4-3Z"
        fill={INK}
        strokeWidth="2"
      />
      <g className="animate-tap motion-reduce:animate-none">
        <Tube d="M84 128Q74 156 98 154 118 151 136 142" width={16} />
        <path d="M130 134q10-6 17 0 7 1 7 7-10 8-20 6Z" />
      </g>
    </>
  );
}

/** She sleeps. 130 wide, with the ground 67 below the top. */
export function Cat() {
  return (
    <>
      <g fill={INK}>
        <path d="M22 56Q0 62-12 62" fill="none" strokeWidth="9" />
        <path d="M14 66C8 40 28 26 56 28c8 0 14 2 20 5V16l13 9h12l12-9 1 24c4 14-2 24-12 26Z" />
      </g>
      <g fill="none" stroke="white" strokeWidth="2.5">
        <path d="M83 41q4 4 8 0M100 41q4 4 8 0M94 48l2 2 2-2" />
        <path d="M40 66q2-12 16-12" />
      </g>
    </>
  );
}
