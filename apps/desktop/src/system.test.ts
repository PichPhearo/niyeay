import { describe, expect, it } from "vitest";
import { MAC_TEXTS } from "./language/texts";
import { macNames } from "./system";

describe("texts on a Mac", () => {
  it("use the names of its keys", () => {
    expect(macNames("Ctrl+Alt+K")).toBe("Control+Option+K");
    expect(macNames("Hold two of Ctrl, Alt and Shift")).toBe("Hold two of Control, Option and Shift");
    // A shortcut that only ends like the keys for pasting.
    expect(macNames("Ctrl+Alt+V")).toBe("Control+Option+V");
  });

  it("insert and paste with the Command key", () => {
    const { t, message } = MAC_TEXTS.en;
    expect(t("Insert into {app} (Ctrl+Enter)", { app: "Notes" })).toBe("Insert into Notes (Cmd+Enter)");
    expect(message("Press Ctrl+V there.")).toBe("Press Cmd+V there.");
  });

  it("do not change the names of other apps", () => {
    const { t } = MAC_TEXTS.km;
    expect(t("Insert into {app} (Ctrl+Enter)", { app: "Windows App" })).toContain("Windows App");
  });
});
