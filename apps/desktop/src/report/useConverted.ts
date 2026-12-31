import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

/** Long enough that not every letter is converted. */
const PAUSE_MS = 150;

/** What Niyeay writes for `typed`. `text` is empty until it is known. */
export function useConverted(typed: string) {
  const [result, setResult] = useState({ typed: "", text: "" });
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let isCurrent = true;
    const timer = setTimeout(() => {
      invoke<string>("convert_text", { text: typed }).then(
        (text) => {
          if (isCurrent) {
            setResult({ typed, text });
            setError(null);
          }
        },
        (reason: unknown) => {
          if (isCurrent) {
            setError(String(reason));
          }
        },
      );
    }, PAUSE_MS);
    return () => {
      isCurrent = false;
      clearTimeout(timer);
    };
  }, [typed]);

  // Never the answer to an earlier text.
  return { text: result.typed === typed ? result.text : "", error };
}
