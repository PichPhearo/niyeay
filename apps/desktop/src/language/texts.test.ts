import { describe, expect, it } from "vitest";
import { KHMER, KHMER_MESSAGES } from "./khmer";
import { TEXTS } from "./texts";

const { t, message } = TEXTS.km;

/** The code that makes the messages. */
const SOURCES = Object.values({
  ...import.meta.glob<string>(
    ["../../src-tauri/src/**/*.rs", "../../../../crates/*/src/**/*.rs", "../voice/useVoice.ts"],
    { query: "?raw", import: "default", eager: true },
  ),
}).join("\n");

/** Names of places differ, and Rust writes quotation marks in another way. */
const comparable = (text: string) => text.replace(/\\"/g, '"').replace(/\{\w*\}/g, "{}");
const placesIn = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();

describe("Khmer texts", () => {
  it("have the same places as the English ones", () => {
    for (const [english, khmer] of Object.entries({ ...KHMER, ...KHMER_MESSAGES })) {
      expect(placesIn(khmer), english).toEqual(placesIn(english));
    }
  });

  it("are filled in", () => {
    expect(t("Download {size}", { size: "424 MB" })).toBe("ទាញយក 424 MB");
    expect(TEXTS.en.t("Download {size}", { size: "424 MB" })).toBe("Download 424 MB");
  });
});

describe("Khmer messages", () => {
  it("belong to messages that still exist", () => {
    const code = comparable(SOURCES);
    const gone = Object.keys(KHMER_MESSAGES).filter((text) => !code.includes(`"${comparable(text)}"`));
    expect(gone).toEqual([]);
  });

  it("are found when something was filled in", () => {
    expect(message("Another app already uses Ctrl+Alt+K.")).toBe(
      "កម្មវិធីផ្សេងកំពុងប្រើ Ctrl+Alt+K។",
    );
  });

  it("can contain another message", () => {
    expect(message('Line 5: "h" is not a Khmer character.')).toBe(
      "បន្ទាត់ទី 5៖ «h» មិនមែនជាតួអក្សរខ្មែរទេ។",
    );
  });

  it("stay English when they are not known", () => {
    expect(message("Something new.")).toBe("Something new.");
    expect(TEXTS.en.message("No speech was heard.")).toBe("No speech was heard.");
  });
});
