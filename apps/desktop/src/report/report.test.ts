import { describe, expect, it } from "vitest";
import { reportText } from "./report";

describe("the report of a wrong word", () => {
  it("has what we need to correct it and nothing else", () => {
    const word = { typed: "prek", written: "ព្រែក", wanted: "ព្រឹក" };
    expect(reportText(word, "Niyeay 0.1.4, Windows")).toBe(
      "Typed: prek\nNiyeay wrote: ព្រែក\nShould be: ព្រឹក\nNiyeay 0.1.4, Windows",
    );
  });

  it("keeps every answer in one line", () => {
    const word = { typed: " nham\nbay ", written: "ញ៉ាំបាយ", wanted: "ញ៉ាំ  បាយ" };
    expect(reportText(word, "Niyeay").split("\n")).toEqual([
      "Typed: nham bay",
      "Niyeay wrote: ញ៉ាំបាយ",
      "Should be: ញ៉ាំ បាយ",
      "Niyeay",
    ]);
  });
});
