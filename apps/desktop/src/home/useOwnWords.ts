import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { useTexts } from "../language/LanguageProvider";
import { exportMessage, importMessage } from "./wordsFile";
import type { Exported, Imported } from "./wordsFile";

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
  const texts = useTexts();
  const [words, setWords] = useState<OwnWord[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  /** What the last import or export did. */
  const [notice, setNotice] = useState<string | null>(null);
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
    setNotice(null);
    await invoke("save_own_word", { id, latin, khmer });
    setVersion((version) => version + 1);
  }, []);

  const remove = useCallback(async (id: number): Promise<void> => {
    setNotice(null);
    try {
      await invoke("delete_own_word", { id });
      setVersion((version) => version + 1);
    } catch (reason) {
      setError(String(reason));
    }
  }, []);

  /** Lets the user save all words as a file. */
  const exportAll = useCallback(async (): Promise<void> => {
    setNotice(null);
    setError(null);
    try {
      const result = await invoke<Exported | null>("export_own_words");
      setNotice(result && exportMessage(result, texts));
    } catch (reason) {
      setError(String(reason));
    }
  }, [texts]);

  /** Lets the user choose a file and adds its words. */
  const importFile = useCallback(async (): Promise<void> => {
    setNotice(null);
    setError(null);
    try {
      const result = await invoke<Imported | null>("import_own_words");
      setNotice(result && importMessage(result, texts));
      setVersion((version) => version + 1);
    } catch (reason) {
      setError(String(reason));
    }
  }, [texts]);

  return { words, error, notice, save, remove, exportAll, importFile };
}
