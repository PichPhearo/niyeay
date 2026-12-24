import { useEffect, useState } from "react";
import { dictionaryInfo } from "./engine";

/** Fewer words than this cannot cover everyday typing. */
const SMALL_DICTIONARY = 1000;

export function DictionaryStatus() {
  const [status, setStatus] = useState("Loading dictionary…");

  useEffect(() => {
    dictionaryInfo().then(
      ({ words }) => {
        const count = words.toLocaleString("en");
        setStatus(
          words < SMALL_DICTIONARY
            ? `Sample dictionary: only ${count} words`
            : `${count} words, works offline`,
        );
      },
      (reason: unknown) => setStatus(String(reason)),
    );
  }, []);

  return <p role="status">{status}</p>;
}
