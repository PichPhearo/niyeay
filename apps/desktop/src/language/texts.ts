import { macNames } from "../system";
import { KHMER, KHMER_MESSAGES } from "./khmer";

/** Keep in step with `Language` in `settings.rs`. */
export type Language = "en" | "km";

/** A text of the pages, in English. */
export type Text = keyof typeof KHMER;

type Values = Record<string, string | number>;

export interface Texts {
  language: Language;
  /** The text in the chosen language, with `{name}` filled in from `values`. */
  t: (text: Text, values?: Values) => string;
  /** The same for a message from Rust. One that is not known stays English. */
  message: (english: string) => string;
}

/** A place that is filled in, such as `{name}`. */
const PLACE = /\{(\w+)\}/g;

function fill(text: string, values: Values): string {
  return text.replace(PLACE, (place, name: string) => String(values[name] ?? place));
}

/** Finds a message again after its places were filled in. */
interface Pattern {
  names: string[];
  expression: RegExp;
  khmer: string;
}

const PATTERNS: Pattern[] = Object.entries(KHMER_MESSAGES)
  .filter(([english]) => english.includes("{"))
  .map(([english, khmer]) => {
    const parts = english.split(PLACE);
    // Every second part is a name.
    const names = parts.filter((_, index) => index % 2 === 1);
    const source = parts
      .map((part, index) => (index % 2 === 1 ? "([^]+)" : part.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")))
      .join("");
    return { names, expression: new RegExp(`^${source}$`), khmer };
  });

function khmerMessage(english: string): string {
  const known: Record<string, string> = KHMER_MESSAGES;
  const whole = known[english];
  if (whole !== undefined) {
    return whole;
  }
  for (const { names, expression, khmer } of PATTERNS) {
    const found = expression.exec(english);
    if (found) {
      // A message can contain another one, such as why a line could not be used.
      const values = names.map((name, index) => [name, khmerMessage(found[index + 1] ?? "")]);
      return fill(khmer, Object.fromEntries(values) as Values);
    }
  }
  return english;
}

/** `rename` changes the names of keys, but not what is filled in. */
function textsIn(language: Language, rename = (text: string) => text): Texts {
  const isKhmer = language === "km";
  return {
    language,
    t: (text, values = {}) => fill(rename(isKhmer ? KHMER[text] : text), values),
    message: (english) => rename(isKhmer ? khmerMessage(english) : english),
  };
}

export const TEXTS: Record<Language, Texts> = { en: textsIn("en"), km: textsIn("km") };

export const MAC_TEXTS: Record<Language, Texts> = {
  en: textsIn("en", macNames),
  km: textsIn("km", macNames),
};
