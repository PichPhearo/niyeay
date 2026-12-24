import { describe, expect, it } from "vitest";
import { TEXTS } from "../language/texts";
import { megabytes, progressText } from "./bytes";

describe("sizes", () => {
  it("are whole megabytes", () => {
    expect(megabytes(424_032_854)).toBe("424 MB");
    expect(progressText(0, 424_032_854, TEXTS.en)).toBe("0 of 424 MB");
    expect(progressText(423_999_999, 424_032_854, TEXTS.en)).toBe("423 of 424 MB");
    expect(progressText(12_000_000, 424_032_854, TEXTS.km)).toBe("12 / 424 MB");
  });
});
