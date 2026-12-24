import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";

/** A word that the user added. Keep in step with `own_words.rs`. */
export interface OwnWord {
  id: number;
  /** What the user types. */
  latin: string;
  /** The first is used automatically. The others are offered after it. */
  khmer: string[];
}

/** `id` is `null` for a new word. */
export type OwnWordInput = Omit<OwnWord, "id"> & { id: number | null };

/** The words that match a search, `null` until they are known. */
export function useOwnWords(search: string) {
  const [words, setWords] = useState<OwnWord[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  /** Goes up with every change, so that the list is read again. */
  const [version, setVersion] = useState(0);

  useEffect(() => {
    let isCurrent = true;
    invoke<OwnWord[]>("own_words", { search }).then(
      (found) => {
        // The answer to an earlier search can arrive late.
        if (isCurrent) {
          setWords(found);
          setError(null);
        }
      },
      (reason: unknown) => {
        if (isCurrent) {
          setError(String(reason));
        }
      },
    );
    return () => {
      isCurrent = false;
    };
  }, [search, version]);

  /** Fails with a message for the user. */
  const save = useCallback(async ({ id, latin, khmer }: OwnWordInput): Promise<void> => {
    await invoke("save_own_word", { id, latin, khmer });
    setVersion((version) => version + 1);
  }, []);

  const remove = useCallback(async (id: number): Promise<void> => {
    try {
      await invoke("delete_own_word", { id });
      setVersion((version) => version + 1);
    } catch (reason) {
      setError(String(reason));
    }
  }, []);

  return { words, error, save, remove };
}
