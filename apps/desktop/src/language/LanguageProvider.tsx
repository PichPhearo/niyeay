import { createContext, useContext, useLayoutEffect } from "react";
import type { ReactNode } from "react";
import { usePreferences } from "../preferences/usePreferences";
import { IS_MAC } from "../system";
import { MAC_TEXTS, TEXTS } from "./texts";
import type { Text, Texts } from "./texts";

const TextsContext = createContext<Texts>(TEXTS.en);

/** The texts in the language of the user. */
export const useTexts = () => useContext(TextsContext);

/** Shows nothing until the language is known, so that it does not change at the start. */
export function LanguageProvider({ children }: { children: ReactNode }) {
  const { preferences, problem } = usePreferences();
  const language = preferences?.language ?? "en";

  useLayoutEffect(() => {
    // For screen readers and for the shapes of the letters.
    document.documentElement.lang = language;
  }, [language]);

  if (!preferences && !problem) {
    return null;
  }
  return <TextsContext value={(IS_MAC ? MAC_TEXTS : TEXTS)[language]}>{children}</TextsContext>;
}

interface PhraseProps {
  text: Text;
  /** What stands in the places, such as a link. */
  parts: Record<string, ReactNode>;
}

/** A text with more than words in it. Each language has its own order. */
export function Phrase({ text, parts }: PhraseProps) {
  const { t } = useTexts();
  return t(text)
    .split(/\{(\w+)\}/)
    .map((part, index) => (index % 2 === 1 ? <span key={index}>{parts[part]}</span> : part));
}
