import { useSyncExternalStore } from "react";
import { HISTORY } from "./loudness";
import type { Loudness } from "./loudness";

/** Places of the bars, counted from the middle. */
const BARS = Array.from({ length: 2 * HISTORY - 1 }, (_, index) => Math.abs(index - HISTORY + 1));
/** The height of a bar in silence, as a part of the full height. */
const QUIET = 0.08;

interface Props {
  loudness: Loudness;
  /** The recording ended and is being turned into text. */
  isWriting: boolean;
}

/**
 * Moves with the voice. The newest sound is in the middle and runs outwards,
 * getting smaller towards the edges.
 */
export function VoiceWave({ loudness, isWriting }: Props) {
  const levels = useSyncExternalStore(loudness.subscribe, loudness.current);

  return (
    <div
      aria-hidden="true"
      data-wave
      className={`flex h-full animate-fade items-center justify-center gap-1 box:h-12 ${
        isWriting ? "text-muted" : "text-ink"
      }`}
    >
      {BARS.map((place, index) => {
        const height = QUIET + (1 - QUIET) * (levels[place] ?? 0) * (1 - place / HISTORY) ** 0.7;
        return (
          <span
            key={index}
            style={{
              transform: `scaleY(${isWriting ? QUIET : height})`,
              animationDelay: `${place * 60}ms`,
            }}
            className={`h-10 w-[3px] rounded-full bg-current transition-transform duration-100 ease-out motion-reduce:transition-none box:h-9 ${
              isWriting ? "animate-pulse motion-reduce:animate-none" : ""
            }`}
          />
        );
      })}
    </div>
  );
}
