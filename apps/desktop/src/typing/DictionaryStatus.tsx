import { useEffect, useState } from "react";
import { useTexts } from "../language/LanguageProvider";
import { dictionaryInfo } from "./engine";

/** Fewer words than this cannot cover everyday typing. */
const SMALL_DICTIONARY = 1000;

export function DictionaryStatus() {
  const { t, message } = useTexts();
  const [words, setWords] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    dictionaryInfo().then(
      ({ words }) => setWords(words),
      (reason: unknown) => setError(String(reason)),
    );
  }, []);

  if (error) {
    return <p role="status">{message(error)}</p>;
  }
  const isSmall = words !== null && words < SMALL_DICTIONARY;
  return (
    <p role="status">
      {words === null
        ? t("Loading dictionary…")
        : t(isSmall ? "Sample dictionary: only {count} words" : "{count} words, works offline", {
            count: words.toLocaleString("en"),
          })}
    </p>
  );
}
