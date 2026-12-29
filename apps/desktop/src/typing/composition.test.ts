import { describe, expect, it } from "vitest";
import {
  keyAction,
  positionAfterReplacing,
  signBefore,
  spokenAfter,
  wordBefore,
} from "./composition";

const press = (key: string, modifiers = {}) => ({
  key,
  ctrlKey: false,
  altKey: false,
  metaKey: false,
  ...modifiers,
});

describe("signBefore", () => {
  const find = (text: string) => signBefore(text, text.length)?.text;

  it("finds numbers", () => {
    expect(signBefore("ខ្ញុំ25", 7)).toEqual({ text: "25", start: 5, end: 7 });
    expect(find("1,500")).toBe("500");
    expect(find("tov 3")).toBe("3");
  });

  it("finds a full stop after a Khmer word or number", () => {
    for (const text of ["ទៅ.", "យូរៗ.", "២០២៦.", "3."]) {
      expect(find(text), text).toBe(".");
    }
    for (const text of [".", "ទៅ .", "ទៅ..", "។."]) {
      expect(find(text), text).toBeUndefined();
    }
  });

  it("leaves names, versions and addresses alone", () => {
    for (const text of ["MP3", "v1.2", "v1.", "ok.", "a@b1", "tov", ""]) {
      expect(find(text), text).toBeUndefined();
    }
  });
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
  it("adds a space only after Latin letters and beside numbers", () => {
    expect(spokenAfter("Game", "ខ្ញុំ")).toBe(" ខ្ញុំ");
    expect(spokenAfter("2", "ខ្ញុំ")).toBe(" ខ្ញុំ");
    expect(spokenAfter("២", "ខ្ញុំ")).toBe(" ខ្ញុំ");
    expect(spokenAfter("ថ្លៃ", "25 ដុល្លារ")).toBe(" 25 ដុល្លារ");
    expect(spokenAfter("ថ្លៃ ", "25 ដុល្លារ")).toBe("25 ដុល្លារ");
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

  it("lets a number grow and finishes it with anything else", () => {
    expect(keyAction(press("2"), 3, "number")).toEqual({ type: "none" });
    expect(keyAction(press("Backspace"), 3, "number")).toEqual({ type: "none" });
    for (const key of ["n", ",", "."]) {
      const action = { type: "choose", index: "selected", keepKey: true };
      expect(keyAction(press(key), 3, "number"), key).toEqual(action);
    }
    expect(keyAction(press("ArrowDown"), 3, "number")).toEqual({ type: "move", by: 1 });
  });

  it("only finishes a full stop when the sentence ends", () => {
    for (const key of ["5", ".", "s"]) {
      expect(keyAction(press(key), 3, "mark"), key).toEqual({ type: "none" });
    }
    expect(keyAction(press(" "), 3, "mark").type).toBe("choose");
    expect(keyAction(press(")"), 3, "mark").type).toBe("choose");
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
