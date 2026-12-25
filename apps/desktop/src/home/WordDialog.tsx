import { useEffect, useRef, useState } from "react";
import type { FormEvent } from "react";
import { Button } from "../Button";
import { useTexts } from "../language/LanguageProvider";
import { IconButton } from "./IconButton";
import { WindowBar } from "./WindowBar";
import type { OwnWord, OwnWordInput } from "./useOwnWords";

/** Keep in step with `own_word.rs`. */
const MAX_LETTERS = 40;
const MAX_TEXTS = 5;

const FIELD =
  "h-10 w-full min-w-0 rounded-lg bg-page px-3 outline-none ring-1 ring-line transition-shadow placeholder:text-muted focus:ring-2 focus:ring-accent";

interface Props {
  /** The word to edit, or `null` to add one. */
  word: OwnWord | null;
  /** Fails with a message for the user. */
  onSave: (word: OwnWordInput) => Promise<void>;
  onClose: () => void;
}

/** Adds or edits a word. Rust checks the input. */
export function WordDialog({ word, onSave, onClose }: Props) {
  const { t, message } = useTexts();
  const dialog = useRef<HTMLDialogElement>(null);
  const firstField = useRef<HTMLInputElement>(null);
  const [latin, setLatin] = useState(word?.latin ?? "");
  const [texts, setTexts] = useState(() =>
    (word?.khmer ?? [""]).map((text, id) => ({ id, text })),
  );
  const nextId = useRef(texts.length);
  const [error, setError] = useState<string | null>(null);
  const [isSaving, setIsSaving] = useState(false);

  useEffect(() => {
    dialog.current?.showModal();
    // Otherwise a button of the window bar would have the focus.
    firstField.current?.focus();
  }, []);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setIsSaving(true);
    try {
      await onSave({ id: word?.id ?? null, latin, khmer: texts.map(({ text }) => text) });
      onClose();
    } catch (reason) {
      setError(String(reason));
      setIsSaving(false);
    }
  };

  /** Moves a text one place up, so that it is offered earlier. */
  const moveUp = (index: number) => {
    const moved = [...texts];
    moved.splice(index - 1, 0, ...moved.splice(index, 1));
    setTexts(moved);
  };

  return (
    <dialog
      ref={dialog}
      aria-labelledby="word-title"
      onClose={onClose}
      className="m-auto w-[min(27rem,calc(100vw-2rem))] animate-fade rounded-2xl bg-surface p-6 text-sm text-ink shadow-dialog backdrop:animate-fade backdrop:bg-black/40 motion-reduce:animate-none motion-reduce:backdrop:animate-none"
    >
      {/* An open dialog blocks the rest of the page, but not the window itself. */}
      <div className="fixed inset-x-0 top-0">
        <WindowBar />
      </div>
      <form
        onSubmit={(event) => void submit(event)}
        // The message may no longer be true.
        onInput={() => setError(null)}
        className="flex flex-col gap-5"
      >
        <h2 id="word-title" className="text-base font-semibold">
          {t(word ? "Edit word" : "Add word")}
        </h2>
        <label className="flex flex-col gap-1.5">
          <span className="font-medium">{t("When I type")}</span>
          <input
            ref={firstField}
            value={latin}
            onChange={(event) => setLatin(event.target.value)}
            maxLength={MAX_LETTERS}
            spellCheck={false}
            autoComplete="off"
            placeholder={t("Latin letters, like knhom")}
            className={FIELD}
          />
        </label>
        <fieldset className="flex flex-col gap-1.5">
          <legend className="mb-1.5 font-medium">{t("Write in Khmer")}</legend>
          {texts.map(({ id, text }, index) => (
            <div key={id} className="flex items-center gap-1">
              <input
                lang="km"
                aria-label={t("Khmer word {number}", { number: index + 1 })}
                value={text}
                onChange={({ target }) =>
                  setTexts(texts.map((other) => (other.id === id ? { id, text: target.value } : other)))
                }
                spellCheck={false}
                autoComplete="off"
                placeholder={index === 0 ? "ខ្ញុំ" : undefined}
                className={`${FIELD} font-khmer text-lg`}
              />
              {texts.length > 1 && (
                <>
                  <IconButton
                    label={t("Move word {number} up", { number: index + 1 })}
                    disabled={index === 0}
                    onClick={() => moveUp(index)}
                  >
                    <path d="M8 13V3.5M4 7.25 8 3.25l4 4" />
                  </IconButton>
                  <IconButton
                    label={t("Remove word {number}", { number: index + 1 })}
                    onClick={() => setTexts(texts.filter((other) => other.id !== id))}
                  >
                    <path d="m4.5 4.5 7 7M11.5 4.5l-7 7" />
                  </IconButton>
                </>
              )}
            </div>
          ))}
          {texts.length > 1 && (
            <p className="text-[13px] text-muted">
              {t("The first one is written automatically. The others are suggestions.")}
            </p>
          )}
          {texts.length < MAX_TEXTS && (
            <div className="mt-1">
              <Button onClick={() => setTexts([...texts, { id: nextId.current++, text: "" }])}>
                {t("Add another Khmer word")}
              </Button>
            </div>
          )}
        </fieldset>
        {error && (
          <p role="alert" className="text-danger">
            {message(error)}
          </p>
        )}
        <div className="flex justify-end gap-2">
          <Button onClick={onClose}>{t("Cancel")}</Button>
          <Button isMain type="submit" disabled={isSaving}>
            {t("Save")}
          </Button>
        </div>
      </form>
    </dialog>
  );
}
