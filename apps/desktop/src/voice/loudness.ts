/** How many levels the wave shows. */
export const HISTORY = 18;

const SILENCE: readonly number[] = new Array<number>(HISTORY).fill(0);

/** The loudness from the microphone, from 0 to 1, as the ear hears it. */
export function heardLevel(level: number): number {
  // Normal speech has a level of about 0.05.
  return Math.min(1, Math.sqrt(Math.max(0, level)) * 2);
}

/**
 * The last levels, newest first. It lives outside React's state, so only the
 * parts that draw it render again, many times per second.
 */
export class Loudness {
  private levels = SILENCE;
  private readonly listeners = new Set<() => void>();

  readonly add = (level: number) => {
    this.change([heardLevel(level), ...this.levels.slice(0, HISTORY - 1)]);
  };

  readonly clear = () => this.change(SILENCE);

  readonly current = () => this.levels;

  readonly subscribe = (listener: () => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  private change(levels: readonly number[]) {
    this.levels = levels;
    this.listeners.forEach((listener) => listener());
  }
}
