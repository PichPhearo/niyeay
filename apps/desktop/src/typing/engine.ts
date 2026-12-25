import { invoke } from "@tauri-apps/api/core";

export interface Suggestion {
  text: string;
  /** True for the text exactly as the user typed it. */
  isOriginal: boolean;
  /** True for numbers and punctuation, which are not remembered. */
  isSign: boolean;
  /** How many of the `pieces` it replaces, counted from the last one. */
  joins: number;
}

/** A word that may be a piece of the word being typed, as in `sil pak`. */
export interface Piece {
  typed: string;
  text: string;
}

/** A part of a text that was converted at once. */
export interface TextPart {
  text: string;
  /** What it was before, or `null` if it did not change. */
  typed: string | null;
  isSign: boolean;
}

export interface DictionaryInfo {
  words: number;
}

/** A word of the current sentence, for choosing it again. */
export interface ConvertedWord {
  typed: string;
  text: string;
  changeable: boolean;
}

/**
 * Texts for one Romanized word, number or full stop, best first. `before` is the text before it, and
 * `pieces` are the last words of that text if they may belong to this word.
 * `sentence` are the last words that lead up to it. `khmerNumbers` puts ១២៣ before 123.
 */
export function suggest(
  word: string,
  before: string,
  pieces: Piece[],
  sentence: Piece[],
  khmerNumbers: boolean,
): Promise<Suggestion[]> {
  const sent = (words: Piece[]) => words.map(({ typed, text }) => ({ typed, text }));
  return invoke<Suggestion[]>("suggest", {
    word,
    before,
    pieces: sent(pieces),
    sentence: sent(sentence),
    khmerNumbers,
  });
}

/** Chooses the changeable words again. Returns one text for each word. */
export function convertSentence(before: string, words: ConvertedWord[]): Promise<string[]> {
  return invoke<string[]>("convert_sentence", { before, words });
}

/**
 * Puts `text` first when `typed` is typed again, if the user wants that. They
 * are the same when the letters should stay as typed.
 */
export function rememberPick(typed: string, text: string): Promise<void> {
  return invoke("remember_pick", { typed, text });
}

export function dictionaryInfo(): Promise<DictionaryInfo> {
  return invoke<DictionaryInfo>("dictionary_info");
}
