import { describe, expect, it } from "vitest";
import { exportMessage, importMessage } from "./wordsFile";

const NOTHING = { added: 0, extended: 0, unchanged: 0, skipped: 0, firstProblem: null };

describe("messages about a file with words", () => {
  it("says what was exported", () => {
    expect(exportMessage({ file: "a.csv", words: 1 })).toBe("Saved 1 word in a.csv.");
    expect(exportMessage({ file: "a.csv", words: 12 })).toBe("Saved 12 words in a.csv.");
  });

  it("only mentions what happened in an import", () => {
    expect(importMessage({ ...NOTHING, added: 2 })).toBe("Added 2 words.");
    expect(importMessage({ ...NOTHING, unchanged: 1 })).toBe("1 word was already there.");
    expect(importMessage(NOTHING)).toBe("There are no words in this file.");
  });

  it("explains the first line that could not be used", () => {
    const result = { added: 1, extended: 1, unchanged: 3, skipped: 2, firstProblem: "Line 4: Why." };
    expect(importMessage(result)).toBe(
      "Added 1 word. 1 word got more Khmer words. 3 words were already there. " +
        "2 lines could not be used. Line 4: Why.",
    );
  });
});
