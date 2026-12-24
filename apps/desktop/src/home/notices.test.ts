import { describe, expect, it } from "vitest";
import { noticesFrom } from "./notices";
import notices from "../../../../THIRD_PARTY_NOTICES.md?raw";
import libraries from "../../../../THIRD_PARTY_LIBRARIES.md?raw";
import rustLock from "../../../../Cargo.lock?raw";
import pageLock from "../../package-lock.json";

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

describe("the licenses of Niyeay", () => {
  const sections = [notices, libraries].flatMap(noticesFrom);

  it("have a different title for each section", () => {
    const titles = sections.map(({ title }) => title);
    expect(titles).toContain("Libraries: MIT License");
    expect(new Set(titles).size).toBe(titles.length);
  });

  // If this fails, run `python scripts/list_libraries.py`.
  it("name the library versions that are in use", () => {
    const rust = [...rustLock.matchAll(/name = "(.+)"\r?\nversion = "(.+)"/g)];
    const pages = Object.entries<{ version?: string }>(pageLock.packages);
    const inUse = new Set([
      ...rust.map(([, name, version]) => `${name} ${version}`),
      ...pages.map(([path, { version }]) => `${path.replace("node_modules/", "")} ${version}`),
    ]);
    const listed = libraries.split(/\r?\n/).filter((line) => /^[a-z@]\S* \d+\.\S+(, |$)/i.test(line));
    const names = listed.flatMap((line) => line.split(", "));
    expect(names.length).toBeGreaterThan(100);
    expect(names.filter((name) => !inUse.has(name))).toEqual([]);
  });
});
