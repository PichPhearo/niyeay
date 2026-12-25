import type { Word } from "./composition";
import type { TextPart } from "./engine";

/** Longer sentences are not chosen together. Keep in step with `suggestions.rs`. */
const MAX_SENTENCE_WORDS = 8;
/** More words than this are not joined. Keep in step with `typing.rs`. */
const MAX_PIECES = 2;
/** How much text before a word is sent along. Enough for the longest word. */
const CONTEXT_LENGTH = 60;

/** A word that was converted and can still be changed. */
export interface Converted extends Word {
  /** What the user typed. */
  typed: string;
  /** True when the user chose it from the list. It never changes by itself. */
  picked: boolean;
  /** True for numbers and punctuation. They are not part of a sentence. */
  isSign: boolean;
}

export function contextBefore(text: string, position: number): string {
  return text.slice(Math.max(0, position - CONTEXT_LENGTH), position);
}

/** The converted words of a text that is made of `parts`. */
export function convertedIn(parts: TextPart[]): Converted[] {
  let end = 0;
  return parts.flatMap(({ text, typed, isSign }) => {
    const start = end;
    end += text.length;
    return typed === null ? [] : [{ text, start, end, typed, picked: false, isSign }];
  });
}

/** Drops words that the user has edited since they were converted. */
export function stillInText<T extends Word>(words: T[], text: string): T[] {
  return words.filter((word) => text.slice(word.start, word.end) === word.text);
}

/** The words that lead up to `position`, with nothing but spaces between them. */
export function sentenceBefore(words: Converted[], position: number, text: string): Converted[] {
  const earlier = words
    .filter((word) => word.end <= position)
    .sort((a, b) => b.start - a.start);
  const sentence: Converted[] = [];
  let start = position;
  for (const word of earlier) {
    const isNext = /^ *$/.test(text.slice(word.end, start));
    // One more word follows.
    if (!isNext || word.isSign || sentence.length === MAX_SENTENCE_WORDS - 1) {
      break;
    }
    sentence.unshift(word);
    start = word.start;
  }
  return sentence;
}

/**
 * The words directly before `position` that may be pieces of one word, as in
 * `sil pak`. Words that the user picked are complete.
 */
export function piecesBefore(words: Converted[], position: number, text: string): Converted[] {
  const pieces: Converted[] = [];
  let start = position;
  while (pieces.length < MAX_PIECES) {
    // Choosing a Khmer word uses up the space. Latin letters keep it.
    const word = words.find((other) => {
      const gap = other.text === other.typed ? " " : "";
      return !other.picked && !other.isSign && text.slice(other.end, start) === gap && other.end <= start;
    });
    if (!word) {
      break;
    }
    pieces.unshift(word);
    start = word.start;
  }
  return pieces;
}

/** The converted word that a click at `position` is on. */
export function wordAt(words: Converted[], position: number): Converted | null {
  return words.find((word) => word.start < position && position <= word.end) ?? null;
}
