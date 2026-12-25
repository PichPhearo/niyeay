import { useCallback, useRef, useState } from "react";
import type { FormEvent, KeyboardEvent } from "react";
import {
  keyAction,
  kindOf,
  positionAfterReplacing,
  signBefore,
  spokenAfter,
  wordBefore,
} from "./composition";
import type { Word } from "./composition";
import { convertSentence, rememberPick, suggest } from "./engine";
import type { Suggestion, TextPart } from "./engine";
import { contextBefore, convertedIn, piecesBefore, sentenceBefore, stillInText, wordAt } from "./sentence";
import type { Converted } from "./sentence";

/** The word whose suggestions are open. */
interface Active {
  /** Its place in the text. */
  word: Word;
  typed: string;
  /** The words before it that suggestions may join with it. */
  pieces: Converted[];
  /** Set when the user clicked a word that was already converted. */
  reopened: boolean;
  /** `null` until the suggestions arrive. */
  result: Suggestion[] | null;
  finished: Promise<Suggestion[]>;
}

interface Panel {
  suggestions: Suggestion[];
  selected: number;
}

/** The word together with the pieces before it. Without pieces, the word itself. */
function joined(pieces: Converted[], last: Active, text: string): { word: Word; typed: string } {
  const first = pieces[0];
  if (!first) {
    return last;
  }
  const { start } = first;
  const { end } = last.word;
  const typed = [...pieces, last].map((piece) => piece.typed).join("");
  return { word: { text: text.slice(start, end), start, end }, typed };
}

/** Without this, typing works as before, so a failure is not shown. */
function remember(typed: string, text: string) {
  rememberPick(typed, text).catch((reason: unknown) =>
    console.error("The pick was not remembered:", reason),
  );
}

const CLOSED: Panel = { suggestions: [], selected: 0 };

/**
 * Turns Romanized words in a textarea into Khmer. `khmerNumbers` puts ១២៣ before 123.
 *
 * The browser owns the text, so undo, paste and selection work as usual. This
 * hook watches the word at the caret and replaces it when chosen. Earlier words
 * that the user did not pick may still change to fit the sentence.
 */
export function useTyping(khmerNumbers: boolean) {
  const textarea = useRef<HTMLTextAreaElement>(null);
  const active = useRef<Active | null>(null);
  /** A word the user wants to keep as typed, until the caret leaves it. */
  const kept = useRef<Word | null>(null);
  /** Chosen words whose suggestions have not arrived yet. */
  const waiting = useRef<Word[]>([]);
  const converted = useRef<Converted[]>([]);
  /** Latin words that the engine kept. They may be pieces of a Khmer word. */
  const asTyped = useRef<Converted[]>([]);
  const replacing = useRef(false);
  /** Settles when no change to the text is on its way. */
  const changes = useRef<Promise<unknown>>(Promise.resolve());

  const [panel, setPanel] = useState<Panel>(CLOSED);
  const [hasText, setHasText] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const track = useCallback((change: Promise<unknown>) => {
    changes.current = Promise.all([changes.current, change]);
  }, []);

  const close = useCallback(() => {
    active.current = null;
    setPanel(CLOSED);
  }, []);

  const open = useCallback((word: Word, typed: string, reopened: boolean) => {
    const text = textarea.current?.value ?? "";
    const earlier = [...converted.current, ...asTyped.current];
    const canJoin = !reopened && kindOf(typed) === "word";
    const pieces = canJoin ? piecesBefore(earlier, word.start, text) : [];
    const sentence = sentenceBefore(earlier, word.start, text);
    const before = contextBefore(text, word.start);
    const finished = suggest(typed, before, pieces, sentence, khmerNumbers);
    const next: Active = { word, typed, pieces, reopened, result: null, finished };
    active.current = next;
    finished.then(
      (suggestions) => {
        next.result = suggestions;
        setError(null);
        if (active.current === next) {
          const current = suggestions.findIndex((suggestion) => suggestion.text === word.text);
          setPanel({ suggestions, selected: reopened ? Math.max(0, current) : 0 });
        }
      },
      (reason: unknown) => {
        setError(String(reason));
        if (active.current === next) {
          setPanel(CLOSED);
        }
      },
    );
  }, [khmerNumbers]);

  /**
   * Replaces a word in the text and keeps the caret where the user has it.
   * Returns false when the text changed in the meantime.
   */
  const replace = useCallback((target: Word, replacement: string): boolean => {
    const element = textarea.current;
    if (!element || element.value.slice(target.start, target.end) !== target.text) {
      return false;
    }
    const old = { ...target };
    const move = (position: number) => positionAfterReplacing(position, old, replacement.length);
    const { selectionStart, selectionEnd } = element;

    replacing.current = true;
    element.focus();
    element.setSelectionRange(old.start, old.end);
    // Deprecated, but the only way to edit text that keeps undo working.
    if (!document.execCommand("insertText", false, replacement)) {
      element.setRangeText(replacement);
    }
    element.setSelectionRange(move(selectionStart), move(selectionEnd));
    replacing.current = false;

    const others = [
      ...waiting.current,
      ...converted.current,
      ...asTyped.current,
      active.current?.word,
      kept.current,
    ];
    for (const other of new Set(others)) {
      if (other && other !== target && other.start >= old.end) {
        other.start = move(other.start);
        other.end = move(other.end);
      }
    }
    target.text = replacement;
    target.end = old.start + replacement.length;
    return true;
  }, []);

  /** Lets the words before `last` change, now that `last` is known. */
  const adjustSentence = useCallback(
    (last: Converted) => {
      const text = textarea.current?.value ?? "";
      const known = [...converted.current, ...asTyped.current];
      const sentence = [...sentenceBefore(known, last.start, text), last];
      const words = sentence.map((word) => ({
        typed: word.typed,
        text: word.text,
        // The user has just seen and accepted the last word. English words stay.
        changeable: word !== last && !word.picked && word.text !== word.typed,
      }));
      const first = sentence[0];
      if (!first || !words.some((word) => word.changeable)) {
        return;
      }
      const adjusted = convertSentence(contextBefore(text, first.start), words).then(
        (texts) => {
          sentence.forEach((word, index) => {
            const better = texts[index];
            const isOpen = active.current?.word === word;
            // It may have been picked or turned back while we waited.
            const unchanged = word.text === words[index]?.text && !word.picked;
            if (better && better !== word.text && better !== word.typed && unchanged && !isOpen) {
              replace(word, better);
            }
          });
        },
        (reason: unknown) => setError(String(reason)),
      );
      track(adjusted);
    },
    [replace, track],
  );

  /** Puts a suggestion into the text. `isNews` when the user wanted another one than the first. */
  const convert = useCallback(
    (from: Active, choice: Suggestion, picked: boolean, isNews: boolean) => {
      const pieces = from.pieces.slice(from.pieces.length - choice.joins);
      const { word, typed } = joined(pieces, from, textarea.current?.value ?? "");
      if (!replace(word, choice.text)) {
        return;
      }
      if (isNews && !choice.isSign) {
        remember(typed, choice.text);
      }
      const isReplaced = (other: Word) => other === word || pieces.some((p) => p === other);
      converted.current = converted.current.filter((other) => !isReplaced(other));
      asTyped.current = asTyped.current.filter((other) => !isReplaced(other));
      if (choice.isOriginal) {
        return;
      }
      const { isSign } = choice;
      const result: Converted = { ...word, typed, picked, isSign };
      converted.current.push(result);
      if (!from.reopened && !isSign) {
        adjustSentence(result);
      }
    },
    [adjustSentence, replace],
  );

  /** Remembers a word that the engine, not the user, kept as typed. */
  const keepAsTyped = useCallback((word: Word, picked: boolean) => {
    if (!picked && kindOf(word.text) === "word") {
      asTyped.current.push({ ...word, typed: word.text, picked, isSign: false });
    }
  }, []);

  /** Uses a suggestion. Returns false when the text stays as it is. */
  const choose = useCallback(
    (index: number, picked = true): boolean => {
      const from = active.current;
      if (!from) {
        return false;
      }
      close();
      const isNews = picked && (index > 0 || from.reopened);
      if (from.result) {
        const choice = from.result[index];
        if (choice && choice.text !== from.word.text) {
          convert(from, choice, picked, isNews);
          return true;
        }
        if (from.reopened) {
          const same = converted.current.find((word) => word === from.word);
          if (same) {
            same.picked = true;
          }
        } else {
          kept.current = from.word;
          keepAsTyped(from.word, picked);
          if (choice && isNews && !choice.isSign) {
            remember(from.typed, choice.text);
          }
        }
        return false;
      }
      // A fast typist finished the word before its suggestions arrived.
      waiting.current.push(from.word);
      const chosen = from.finished
        .then((suggestions) => {
          const choice = suggestions[index];
          if (choice && choice.text !== from.word.text) {
            convert(from, choice, picked, isNews);
          } else {
            keepAsTyped(from.word, picked);
          }
        })
        .catch(() => undefined) // already shown by `open`
        .finally(() => {
          waiting.current = waiting.current.filter((other) => other !== from.word);
        });
      track(chosen);
      return true;
    },
    [close, convert, keepAsTyped, track],
  );

  /** Converts the word at the caret and waits until the text is final. */
  const finish = useCallback(async (): Promise<string> => {
    if (active.current) {
      choose(active.current.result ? panel.selected : 0, false);
    }
    let last: Promise<unknown> | null = null;
    // One change can cause another.
    while (last !== changes.current) {
      last = changes.current;
      await last;
    }
    return textarea.current?.value ?? "";
  }, [choose, panel]);

  /** Empties the text. Undo brings it back. */
  const clear = useCallback(() => {
    textarea.current?.focus();
    textarea.current?.select();
    document.execCommand("delete");
  }, []);

  /** Shows a converted text instead of the text before. Undo brings that back. */
  const show = useCallback(
    async (parts: TextPart[]) => {
      await finish();
      const element = textarea.current;
      if (!element) {
        return;
      }
      const text = parts.map((part) => part.text).join("");
      element.focus();
      element.select();
      replacing.current = true;
      if (!document.execCommand("insertText", false, text)) {
        element.value = text;
        setHasText(text !== "");
      }
      replacing.current = false;
      kept.current = null;
      asTyped.current = [];
      // The user can click each word to choose another one.
      converted.current = convertedIn(parts);
    },
    [finish],
  );

  /** Adds spoken text at the caret. Undo removes it. */
  const addSpoken = useCallback(
    async (spoken: string) => {
      await finish();
      const element = textarea.current;
      if (!element) {
        return;
      }
      const { selectionStart, selectionEnd, value } = element;
      const added = spokenAfter(value.slice(0, selectionStart), spoken);
      element.focus();
      // The text cannot have the focus while the box is closed.
      const isFocused = document.activeElement === element;
      if (!isFocused || !document.execCommand("insertText", false, added)) {
        element.setRangeText(added, selectionStart, selectionEnd, "end");
        element.dispatchEvent(new InputEvent("input", { bubbles: true }));
      }
    },
    [finish],
  );

  const onInput = useCallback(
    (event: FormEvent<HTMLTextAreaElement>) => {
      const element = event.currentTarget;
      setHasText(element.value !== "");
      if (replacing.current) {
        return;
      }
      converted.current = stillInText(converted.current, element.value);
      asTyped.current = stillInText(asTyped.current, element.value);
      const { inputType, isComposing } = event.nativeEvent as InputEvent;
      const isTyping = inputType === "insertText" || inputType === "deleteContentBackward";
      const from = Math.max(0, ...waiting.current.map((other) => other.end));
      const caret = element.selectionStart;
      const start = from <= caret ? from : 0;
      const found =
        isTyping && !isComposing
          ? (wordBefore(element.value, caret, start) ?? signBefore(element.value, caret, start))
          : null;
      const staysKept = found !== null && found.start === kept.current?.start;
      kept.current = staysKept ? found : null;
      if (!found || staysKept) {
        close();
        return;
      }
      open(found, found.text, false);
    },
    [close, open],
  );

  const onKeyDown = useCallback(
    (event: KeyboardEvent<HTMLTextAreaElement>) => {
      const from = active.current;
      if (!from || event.nativeEvent.isComposing) {
        return;
      }
      const count = panel.suggestions.length;
      const kind = kindOf(from.typed);
      const action = keyAction(event, count, kind);
      switch (action.type) {
        case "none":
          return;
        case "move":
          event.preventDefault();
          if (count > 0) {
            const selected = (panel.selected + action.by + count) % count;
            setPanel({ ...panel, selected });
          }
          return;
        case "dismiss":
          event.preventDefault();
          if (!from.reopened) {
            kept.current = from.word;
          }
          close();
          return;
        case "choose": {
          // The marked suggestion may still belong to a shorter word.
          const marked = from.result ? panel.selected : 0;
          const index = action.index === "selected" ? marked : action.index;
          const picked = action.index !== "selected" || marked !== 0 || from.reopened;
          const isReady = from.result !== null;
          const replaced = choose(index, picked);
          // A Khmer word uses up the space. Numbers and marks need it.
          const typesSpace = event.key === " " && (!replaced || kind !== "word");
          // Enter only starts a new line if there was nothing to choose.
          const typesLine =
            event.key === "Enter" && kind !== "word" && !picked && !(replaced && isReady);
          const typesKey = !from.reopened && (typesSpace || typesLine);
          if (!action.keepKey && !typesKey) {
            event.preventDefault();
          }
        }
      }
    },
    [choose, close, panel],
  );

  /** Closes the suggestions when the caret leaves the word. */
  const onSelect = useCallback(() => {
    const element = textarea.current;
    if (replacing.current || !element) {
      return;
    }
    const { selectionStart, selectionEnd } = element;
    const from = active.current;
    if (from) {
      const earliest = from.reopened ? from.word.start + 1 : from.word.end;
      if (selectionStart < earliest || selectionEnd > from.word.end) {
        close();
      }
    }
    const { current } = kept;
    if (current && (selectionStart !== current.end || selectionEnd !== current.end)) {
      kept.current = null;
    }
  }, [close]);

  /** Opens the suggestions of a converted word again. */
  const onClick = useCallback(() => {
    const element = textarea.current;
    if (!element || element.selectionStart !== element.selectionEnd) {
      return;
    }
    const word = wordAt(converted.current, element.selectionStart);
    if (word && active.current?.word !== word) {
      open(word, word.typed, true);
    }
  }, [open]);

  return {
    textarea,
    panel,
    hasText,
    error,
    choose,
    finish,
    addSpoken,
    show,
    clear,
    onInput,
    onKeyDown,
    onSelect,
    onClick,
  };
}
