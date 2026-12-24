import type { Text, Texts } from "../language/texts";

/** Keep in step with `own_words.rs`. */
export interface Exported {
  file: string;
  words: number;
}

/** What became of the lines of a file. Keep in step with `own_words.rs`. */
export interface Imported {
  added: number;
  /** Words that were there and got another Khmer word. */
  extended: number;
  /** Words that were already there. */
  unchanged: number;
  /** Lines that could not be used. */
  skipped: number;
  firstProblem: string | null;
}

const countWords = (count: number, { t }: Texts) =>
  t(count === 1 ? "{count} word" : "{count} words", { count });

export function exportMessage({ file, words }: Exported, texts: Texts): string {
  return texts.t("Saved {words} in {file}.", { words: countWords(words, texts), file });
}

export function importMessage(result: Imported, texts: Texts): string {
  const { added, extended, unchanged, skipped, firstProblem } = result;
  const { t, message } = texts;
  const about = (text: Text, count: number) => t(text, { words: countWords(count, texts) });
  const parts = [
    added > 0 && about("Added {words}.", added),
    extended > 0 && about("{words} got more Khmer words.", extended),
    unchanged > 0 &&
      about(
        unchanged === 1 ? "{words} was already there." : "{words} were already there.",
        unchanged,
      ),
    skipped > 0 &&
      t(skipped === 1 ? "{count} line could not be used." : "{count} lines could not be used.", {
        count: skipped,
      }),
    firstProblem !== null && message(firstProblem),
  ].filter((part) => part !== false);
  return parts.length > 0 ? parts.join(" ") : t("There are no words in this file.");
}
