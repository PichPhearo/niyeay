import { describe, expect, it } from "vitest";
import { stepsFor } from "./steps";

describe("the guide for new users", () => {
  it("asks for the language first", () => {
    expect(stepsFor("notInstalled")[0]).toBe("language");
  });

  it("explains voice typing only where it can be used", () => {
    expect(stepsFor("ready")).toContain("speaking");
    expect(stepsFor(null)).toContain("speaking");
    expect(stepsFor("notAvailable")).toEqual(["language", "typing", "convert", "ready"]);
  });
});
