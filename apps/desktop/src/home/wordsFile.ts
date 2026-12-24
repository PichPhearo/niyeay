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

const count = (number: number, one: string, many = `${one}s`) =>
  `${number} ${number === 1 ? one : many}`;

export function exportMessage({ file, words }: Exported): string {
  return `Saved ${count(words, "word")} in ${file}.`;
}

export function importMessage(result: Imported): string {
  const { added, extended, unchanged, skipped, firstProblem } = result;
  const parts = [
    added > 0 && `Added ${count(added, "word")}.`,
    extended > 0 && `${count(extended, "word")} got more Khmer words.`,
    unchanged > 0 && `${count(unchanged, "word was", "words were")} already there.`,
    skipped > 0 && `${count(skipped, "line")} could not be used. ${firstProblem ?? ""}`.trim(),
  ].filter((part) => part !== false);
  return parts.length > 0 ? parts.join(" ") : "There are no words in this file.";
}
