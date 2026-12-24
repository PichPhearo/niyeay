import { describe, expect, it } from "vitest";
import { shortcutFrom } from "./shortcut";

const press = (code: string, held: string) => ({
  code,
  ctrlKey: held.includes("c"),
  altKey: held.includes("a"),
  shiftKey: held.includes("s"),
});

describe("shortcutFrom", () => {
  it("waits for a key that is not held", () => {
    expect(shortcutFrom(press("ControlLeft", "c"))).toEqual({ keys: "Ctrl", isComplete: false });
    expect(shortcutFrom(press("AltRight", "ca"))).toEqual({ keys: "Ctrl+Alt", isComplete: false });
    expect(shortcutFrom(press("ShiftLeft", ""))).toEqual({ keys: "", isComplete: false });
  });

  it("names the place of the key, not its letter", () => {
    expect(shortcutFrom(press("KeyK", "ca"))).toEqual({ keys: "Ctrl+Alt+KeyK", isComplete: true });
    expect(shortcutFrom(press("Space", "sc"))).toEqual({
      keys: "Ctrl+Shift+Space",
      isComplete: true,
    });
  });
});
