import { describe, expect, it, vi } from "vitest";
import { HISTORY, Loudness, heardLevel } from "./loudness";

describe("heardLevel", () => {
  it("stays between 0 and 1 and grows with the sound", () => {
    expect(heardLevel(-1)).toBe(0);
    expect(heardLevel(0)).toBe(0);
    expect(heardLevel(0.05)).toBeGreaterThan(0.4);
    expect(heardLevel(0.05)).toBeGreaterThan(heardLevel(0.01));
    expect(heardLevel(5)).toBe(1);
  });
});

describe("Loudness", () => {
  it("keeps the newest levels first and never grows", () => {
    const loudness = new Loudness();
    for (let count = 0; count < HISTORY + 5; count += 1) {
      loudness.add(0);
    }
    loudness.add(1);
    expect(loudness.current()).toHaveLength(HISTORY);
    expect(loudness.current().slice(0, 2)).toEqual([1, 0]);
    loudness.clear();
    expect(Math.max(...loudness.current())).toBe(0);
  });

  it("tells its listeners until they leave", () => {
    const loudness = new Loudness();
    const listener = vi.fn();
    const leave = loudness.subscribe(listener);
    loudness.add(0.1);
    leave();
    loudness.add(0.1);
    expect(listener).toHaveBeenCalledTimes(1);
  });
});
