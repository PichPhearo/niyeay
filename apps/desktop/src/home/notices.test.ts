import { describe, expect, it } from "vitest";
import { noticesFrom } from "./notices";

describe("noticesFrom", () => {
  it("reads each section as plain text", () => {
    const markdown =
      "# Notices\r\n\r\n## First work\r\n\r\n`a.rs` is based on\r\n[this](https://example.org).\r\n\r\n" +
      "> License\r\n>\r\n> One\r\n> two.\r\n\r\n## Second work\r\n\r\nText.\r\n";
    expect(noticesFrom(markdown)).toEqual([
      {
        title: "First work",
        paragraphs: ["a.rs is based on this (https://example.org).", "License", "One two."],
      },
      { title: "Second work", paragraphs: ["Text."] },
    ]);
  });

  it("finds nothing in a text without sections", () => {
    expect(noticesFrom("# Notices\n")).toEqual([]);
  });
});
