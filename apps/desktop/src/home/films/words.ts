import type { Suggestion } from "../../typing/engine";

/** What the engine really suggests, the typed letters last. */
function suggestionsFor(typed: string, khmer: string): Suggestion[] {
  return [...khmer.split(" "), typed].map((text) => ({
    text,
    isOriginal: text === typed,
    isSign: false,
    joins: 0,
  }));
}

/** Typing `knhom`, letter by letter. */
export const KNHOM = [
  { typed: "k", suggestions: suggestionsFor("k", "ក្នុង គេ ក៏ ខ្ញុំ ការ") },
  { typed: "kn", suggestions: suggestionsFor("kn", "ក្នុង ខ្ញុំ ខណៈ គេ ក៏") },
  { typed: "knh", suggestions: suggestionsFor("knh", "ខ្ញុំ ក្នុង ឃើញ កោះ អញ") },
  { typed: "knho", suggestions: suggestionsFor("knho", "ខ្ញុំ គ្នា ក្នុង កញ្ញា កំណត់") },
  { typed: "knhom", suggestions: suggestionsFor("knhom", "ខ្ញុំ ក្រោម ខំ ញ៉ាំ ក្រុម") },
];

/** `tov` after ខ្ញុំ. */
export const TOV = suggestionsFor("tov", "ទៅ នៅ ត្រូវ ថា នូវ");

export const DER = suggestionsFor("der", "ដើរ ដេរ ដែល ដែរ បើ");
/** After the user picked ដែរ. */
export const DER_AGAIN = suggestionsFor("der", "ដែរ ដើរ ដេរ ដែល បើ");

/** With បងស្រី as an own word for `bsr`. */
export const BSR = suggestionsFor("bsr", "បងស្រី បើ បាន បង អស់");

function numbersFrom(texts: string[]): Suggestion[] {
  return texts.map((text) => ({ text, isOriginal: text === "25", isSign: true, joins: 0 }));
}

export const LATIN_NUMBERS = numbersFrom(["25", "២៥", "25៛"]);
export const KHMER_NUMBERS = numbersFrom(["២៥", "25", "២៥៛"]);
