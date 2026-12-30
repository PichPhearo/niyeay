import { describe, expect, it } from "vitest";
import { stepsFor } from "./steps";

const WINDOWS = { voice: "ready", needsPermission: false, canConvert: true } as const;

describe("the guide for new users", () => {
  it("asks for the language first", () => {
    expect(stepsFor({ ...WINDOWS, voice: "notInstalled" })[0]).toBe("language");
  });

  it("explains voice typing only where it can be used", () => {
    expect(stepsFor(WINDOWS)).toContain("speaking");
    expect(stepsFor({ ...WINDOWS, voice: null })).toContain("speaking");
    expect(stepsFor({ ...WINDOWS, voice: "notAvailable" })).toEqual([
      "language",
      "typing",
      "convert",
      "ready",
    ]);
  });

  it("asks for permission on a Mac", () => {
    const mac = { voice: "notAvailable", needsPermission: true, canConvert: false } as const;
    expect(stepsFor(mac)).toEqual(["language", "typing", "permission", "ready"]);
  });
});
