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
  { typed: "kn", suggestions: suggestionsFor("kn", "ក្នុង ខ្ញុំ គ្នា កូន ខណៈ") },
  { typed: "knh", suggestions: suggestionsFor("knh", "ខ្ញុំ ក្នុង គ្នា ឃើញ ខញុ") },
  { typed: "knho", suggestions: suggestionsFor("knho", "ខ្ញុំ គ្នា ក្នុង ខណៈ កញ្ញា") },
  { typed: "knhom", suggestions: suggestionsFor("knhom", "ខ្ញុំ ញ៉ាំ ខំ ខាំ ខម") },
];

/** `tov` after ខ្ញុំ. */
export const TOV = suggestionsFor("tov", "ទៅ នៅ ត្រូវ ទេ ទៅដល់");

export const DER = suggestionsFor("der", "ដែរ ដើរ ដេរ តើ ដើម");
/** After the user picked ដើរ. */
export const DER_AGAIN = suggestionsFor("der", "ដើរ ដែរ ដេរ តើ ដើម");

/** `nuk` after ខ្ញុំ, when the whole sentence is read and when it is not. */
export const NUK_READ = suggestionsFor("nuk", "នឹក អ្នក នុក នោះ និក");
export const NUK_ALONE = suggestionsFor("nuk", "អ្នក នឹក នាក់ នោះ នុក");

/** With បងស្រី as an own word for `bsr`. */
export const BSR = suggestionsFor("bsr", "បងស្រី បើ បាន បង អស់");

function numbersFrom(texts: string[]): Suggestion[] {
  return texts.map((text) => ({ text, isOriginal: text === "25", isSign: true, joins: 0 }));
}

export const LATIN_NUMBERS = numbersFrom(["25", "២៥", "25៛"]);
export const KHMER_NUMBERS = numbersFrom(["២៥", "25", "២៥៛"]);
