export interface WrongWord {
  /** What the user typed. */
  typed: string;
  /** What Niyeay makes of it. Empty until it is known. */
  written: string;
  /** What the user wanted. */
  wanted: string;
}

/** In one line, so that nobody mistakes a part of it for another line of the report. */
const oneLine = (text: string) => text.trim().replace(/\s+/g, " ");

/**
 * The message that the user sends. Always in English and in this order, so that
 * reports in both languages can be read together.
 */
export function reportText({ typed, written, wanted }: WrongWord, version: string): string {
  return [
    `Typed: ${oneLine(typed)}`,
    `Niyeay wrote: ${oneLine(written)}`,
    `Should be: ${oneLine(wanted)}`,
    version,
  ].join("\n");
}
