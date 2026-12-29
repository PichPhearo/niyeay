/** Longer runs of letters are not words. Keep in step with `suggestions.rs`. */
const MAX_WORD_LENGTH = 40;

/** A piece of the text. `end` is just after its last character. */
export interface Word {
  text: string;
  start: number;
  end: number;
}

/** Finds the Romanized word that ends at the caret, looking back to `from`. */
export function wordBefore(text: string, caret: number, from = 0): Word | null {
  let start = caret;
  while (start > from && /[a-z]/i.test(text.charAt(start - 1))) {
    start -= 1;
  }
  const length = caret - start;
  if (length === 0 || length > MAX_WORD_LENGTH) {
    return null;
  }
  return { text: text.slice(start, caret), start, end: caret };
}

/**
 * Finds a number, or a full stop after a Khmer word or number, that ends at the
 * caret. Nothing with Latin letters in it, such as `MP3`, `v1.2` or `ok.`
 */
export function signBefore(text: string, caret: number, from = 0): Word | null {
  const before = text.slice(from, caret);
  const sign = /[0-9]+$|(?<=[\u1780-\u17d3\u17d7\u17dd\u17e0-\u17e90-9]\u200b?)\.$/.exec(before)?.[0];
  const together = /\S*$/.exec(before)?.[0] ?? "";
  if (!sign || sign.length > MAX_WORD_LENGTH || /[a-z]/i.test(together)) {
    return null;
  }
  return { text: sign, start: caret - sign.length, end: caret };
}

export type TypedKind = "word" | "number" | "mark";

export function kindOf(typed: string): TypedKind {
  if (typed === ".") {
    return "mark";
  }
  return /^[0-9]+$/.test(typed) ? "number" : "word";
}

/** Where `position` ends up after `word` is replaced by `newLength` characters. */
export function positionAfterReplacing(position: number, word: Word, newLength: number): number {
  if (position <= word.start) {
    return position;
  }
  const newEnd = word.start + newLength;
  return position <= word.end ? newEnd : position - word.end + newEnd;
}

/** Keeps spoken Khmer apart from a Latin word or number right before it, and a spoken number from any text. */
export function spokenAfter(before: string, spoken: string): string {
  const isApart = /[a-z0-9០-៩]$/i.test(before) || (/^[0-9០-៩]/.test(spoken) && /\S$/.test(before));
  return isApart ? ` ${spoken}` : spoken;
}

export type KeyAction =
  | { type: "none" }
  | { type: "move"; by: 1 | -1 }
  | { type: "dismiss" }
  /** `index` is a position in the list, or "selected" for the marked one. */
  | { type: "choose"; index: number | "selected"; keepKey: boolean };

export interface KeyPress {
  key: string;
  ctrlKey: boolean;
  altKey: boolean;
  metaKey: boolean;
}

/** Decides what a key does while suggestions for a word, number or mark are open. */
export function keyAction(
  press: KeyPress,
  optionCount: number,
  kind: TypedKind = "word",
): KeyAction {
  const { key } = press;
  if (press.ctrlKey || press.altKey || press.metaKey) {
    return { type: "none" };
  }
  switch (key) {
    case " ":
    case "Enter":
      return { type: "choose", index: "selected", keepKey: false };
    case "ArrowDown":
      return { type: "move", by: 1 };
    case "ArrowUp":
      return { type: "move", by: -1 };
    case "Escape":
      return { type: "dismiss" };
  }
  if (kind !== "word") {
    // More digits belong to the number, and a digit after a dot makes it decimal.
    // More dots are an ellipsis. A letter after a dot is an abbreviation.
    const goesOn = /^[0-9]$/.test(key) || (kind === "mark" && /^[a-z.]$/i.test(key));
    return key.length > 1 || goesOn
      ? { type: "none" }
      : { type: "choose", index: "selected", keepKey: true };
  }
  if (/^[0-9]$/.test(key)) {
    const index = Number(key) - 1;
    return index >= 0 && index < optionCount
      ? { type: "choose", index, keepKey: false }
      : { type: "none" };
  }
  // Punctuation finishes the word and is typed after it.
  if (key.length === 1 && !/[a-z]/i.test(key)) {
    return { type: "choose", index: "selected", keepKey: true };
  }
  return { type: "none" };
}
