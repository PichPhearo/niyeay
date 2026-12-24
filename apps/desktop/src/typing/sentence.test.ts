import { describe, expect, it } from "vitest";
import { contextBefore, convertedIn, piecesBefore, sentenceUpTo, stillInText, wordAt } from "./sentence";
import type { Converted } from "./sentence";

/** Finds each part in the text, in order, as a converted word. */
function converted(text: string, parts: string[]): Converted[] {
  let from = 0;
  return parts.map((part) => {
    const start = text.indexOf(part, from);
    from = start + part.length;
    return { text: part, start, end: from, typed: "x", picked: false, isSign: false };
  });
}

const upToLast = (text: string, parts: string[]) => {
  const words = converted(text, parts);
  const last = words[words.length - 1] as Converted;
  return sentenceUpTo(words, last, text).map((word) => word.text);
};

describe("convertedIn", () => {
  it("finds the place of each changed part", () => {
    const parts = [
      { text: "Hi ", typed: null, isSign: false },
      { text: "ទៅ", typed: "tov", isSign: false },
      { text: "។", typed: ".", isSign: true },
      { text: "\nok", typed: null, isSign: false },
    ];
    const text = parts.map((part) => part.text).join("");
    const words = convertedIn(parts);
    expect(words.map((word) => word.typed)).toEqual(["tov", "."]);
    expect(stillInText(words, text)).toEqual(words);
    expect(wordAt(words, 4)?.typed).toBe("tov");
  });
});

describe("sentenceUpTo", () => {
  it("joins words with or without spaces between them", () => {
    expect(upToLast("កខ  គ", ["ក", "ខ", "គ"])).toEqual(["ក", "ខ", "គ"]);
  });

  it("stops at numbers and marks", () => {
    const words = converted("ក។ខគ", ["ក", "។", "ខ", "គ"]);
    const mark = words[1] as Converted;
    mark.isSign = true;
    const last = words[3] as Converted;
    expect(sentenceUpTo(words, last, "ក។ខគ").map((word) => word.text)).toEqual(["ខ", "គ"]);
    expect(piecesBefore([mark], 2, "ក។ខគ")).toEqual([]);
  });

  it("stops at anything else", () => {
    expect(upToLast("ក។ខគ", ["ក", "ខ", "គ"])).toEqual(["ខ", "គ"]);
    expect(upToLast("ក Game ខ", ["ក", "ខ"])).toEqual(["ខ"]);
    expect(upToLast("ក\nខ", ["ក", "ខ"])).toEqual(["ខ"]);
  });

  it("takes at most eight words", () => {
    const parts = [..."កខគឃងចឆជឈញ"];
    expect(upToLast(parts.join(""), parts)).toEqual(parts.slice(2));
  });

  it("ignores words after the last one", () => {
    const words = converted("កខ", ["ក", "ខ"]);
    expect(sentenceUpTo(words, words[0] as Converted, "កខ")).toEqual([words[0]]);
  });
});

it("forgets words that were edited or moved", () => {
  const words = converted("កខ", ["ក", "ខ"]);
  expect(stillInText(words, "កគ")).toEqual([words[0]]);
  expect(stillInText(words, "aកខ")).toEqual([]);
});

it("finds the word at a position", () => {
  const words = converted("កក ខខ", ["កក", "ខខ"]);
  expect(wordAt(words, 1)?.text).toBe("កក");
  expect(wordAt(words, 2)?.text).toBe("កក");
  expect(wordAt(words, 5)?.text).toBe("ខខ");
  expect(wordAt(words, 0)).toBeNull();
  expect(wordAt(words, 3)).toBeNull();
});

it("limits the text sent as context", () => {
  expect(contextBefore("abc", 2)).toBe("ab");
  expect(contextBefore("a".repeat(100), 90)).toHaveLength(60);
});

describe("piecesBefore", () => {
  const before = (text: string, words: Converted[]) =>
    piecesBefore(words, text.length, text).map((word) => word.text);

  it("takes the last two words", () => {
    expect(before("កខគ", converted("កខគ", ["ក", "ខ", "គ"]))).toEqual(["ខ", "គ"]);
  });

  it("stops at a space, other text or a picked word", () => {
    expect(before("កខ ", converted("កខ ", ["ក", "ខ"]))).toEqual([]);
    expect(before("ក។ខ", converted("ក។ខ", ["ក", "ខ"]))).toEqual(["ខ"]);
    const words = converted("កខ", ["ក", "ខ"]);
    expect(before("កខ", [{ ...(words[0] as Converted), picked: true }, words[1] as Converted])).toEqual(["ខ"]);
  });

  it("allows the one space after letters that stayed as typed", () => {
    const words = converted("sil ", ["sil"]).map((word) => ({ ...word, typed: "sil" }));
    expect(before("sil ", words)).toEqual(["sil"]);
    expect(before("sil  ", words)).toEqual([]);
  });
});
