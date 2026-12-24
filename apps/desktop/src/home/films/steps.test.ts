import { describe, expect, it } from "vitest";
import { framesOf, together } from "./steps";

const first = { text: "", isOpen: false };

describe("framesOf", () => {
  it("keeps what a step does not mention", () => {
    const frames = framesOf(first, [
      { milliseconds: 100, text: "knhom" },
      { milliseconds: 200, isOpen: true },
    ]);
    expect(frames.map((frame) => frame.scene)).toEqual([
      { text: "knhom", isOpen: false },
      { text: "knhom", isOpen: true },
    ]);
    expect(frames.map((frame) => frame.milliseconds)).toEqual([100, 200]);
  });

  it("leaves the mouse where it was, but clicks only once", () => {
    const button = { on: "button" };
    const frames = framesOf(first, [
      { milliseconds: 100 },
      { milliseconds: 100, mouse: button, isClick: true },
      { milliseconds: 100 },
    ]);
    expect(frames.map((frame) => frame.mouse)).toEqual([null, button, button]);
    expect(frames.map((frame) => frame.isClick)).toEqual([false, true, false]);
  });

  it("does not change the first scene", () => {
    framesOf(first, [{ milliseconds: 100, text: "bong" }]);
    expect(first).toEqual({ text: "", isOpen: false });
  });
});

describe("together", () => {
  const short = [{ milliseconds: 100 }, { milliseconds: 200 }];
  const long = [{ milliseconds: 1000 }];

  it("shows the end of the shorter film longer", () => {
    const longer = [{ milliseconds: 100 }, { milliseconds: 900 }];
    expect(together(short, long)).toEqual([longer, long]);
    expect(together(long, short)).toEqual([long, longer]);
  });

  it("changes nothing when both are equally long", () => {
    expect(together(long, long)).toEqual([long, long]);
  });
});
