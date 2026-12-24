import { describe, expect, it } from "vitest";
import { keyAction, positionAfterReplacing, spokenAfter, wordBefore } from "./composition";

const press = (key: string, modifiers = {}) => ({
  key,
  ctrlKey: false,
  altKey: false,
  metaKey: false,
  ...modifiers,
});

describe("wordBefore", () => {
  it("finds the letters just before the caret", () => {
    expect(wordBefore("ខ្ញុំtov", 8)).toEqual({ text: "tov", start: 5, end: 8 });
    expect(wordBefore("hello World", 11)?.text).toBe("World");
    expect(wordBefore("tov", 2)?.text).toBe("to");
  });

  it("finds nothing after other characters", () => {
    for (const text of ["", "tov ", "ទៅ", "tov2"]) {
      expect(wordBefore(text, text.length)).toBeNull();
    }
  });

  it("does not look back past the given position", () => {
    expect(wordBefore("tovr", 4, 3)).toEqual({ text: "r", start: 3, end: 4 });
  });

  it("ignores letters that are too long to be a word", () => {
    expect(wordBefore("a".repeat(40), 40)).not.toBeNull();
    expect(wordBefore("a".repeat(41), 41)).toBeNull();
  });
});

describe("positionAfterReplacing", () => {
  const word = { text: "knhom", start: 2, end: 7 };

  it("moves positions after the word and keeps those before it", () => {
    expect(positionAfterReplacing(7, word, 3)).toBe(5);
    expect(positionAfterReplacing(9, word, 3)).toBe(7);
    expect(positionAfterReplacing(1, word, 3)).toBe(1);
  });

  it("moves positions inside the word to its new end", () => {
    expect(positionAfterReplacing(4, word, 3)).toBe(5);
  });
});

describe("spokenAfter", () => {
  it("adds a space only after Latin letters and numbers", () => {
    expect(spokenAfter("Game", "ខ្ញុំ")).toBe(" ខ្ញុំ");
    expect(spokenAfter("2", "ខ្ញុំ")).toBe(" ខ្ញុំ");
    for (const before of ["", "ទៅ", "Game ", "?", "\n"]) {
      expect(spokenAfter(before, "ខ្ញុំ")).toBe("ខ្ញុំ");
    }
  });
});

describe("keyAction", () => {
  it("chooses with space, enter and numbers", () => {
    const selected = { type: "choose", index: "selected", keepKey: false };
    expect(keyAction(press(" "), 6)).toEqual(selected);
    expect(keyAction(press("Enter"), 6)).toEqual(selected);
    expect(keyAction(press("2"), 6)).toEqual({ type: "choose", index: 1, keepKey: false });
  });

  it("ignores numbers without a suggestion", () => {
    expect(keyAction(press("0"), 6)).toEqual({ type: "none" });
    expect(keyAction(press("7"), 6)).toEqual({ type: "none" });
  });

  it("types punctuation after the chosen word", () => {
    expect(keyAction(press("?"), 6)).toEqual({ type: "choose", index: "selected", keepKey: true });
  });

  it("moves and dismisses", () => {
    expect(keyAction(press("ArrowDown"), 6)).toEqual({ type: "move", by: 1 });
    expect(keyAction(press("ArrowUp"), 6)).toEqual({ type: "move", by: -1 });
    expect(keyAction(press("Escape"), 6)).toEqual({ type: "dismiss" });
  });

  it("leaves letters, editing keys and shortcuts alone", () => {
    for (const key of ["a", "Z", "Backspace", "ArrowLeft", "Shift", "Tab"]) {
      expect(keyAction(press(key), 6)).toEqual({ type: "none" });
    }
    expect(keyAction(press(" ", { ctrlKey: true }), 6)).toEqual({ type: "none" });
    expect(keyAction(press("v", { metaKey: true }), 6)).toEqual({ type: "none" });
  });
});
