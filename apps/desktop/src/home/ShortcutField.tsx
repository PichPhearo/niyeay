import { useState } from "react";
import type { KeyboardEvent } from "react";
import { Button } from "../Button";
import { useTexts } from "../language/LanguageProvider";
import { shortcutFrom } from "../preferences/shortcut";
import { keyNames } from "../system";

interface Props {
  shortcut: string;
  onChange: (shortcut: string) => void;
}

/** Shows the shortcut. After a click it waits for the new keys. */
export function ShortcutField({ shortcut, onChange }: Props) {
  const { t } = useTexts();
  /** The keys held so far, or `null` when it is not waiting. */
  const [held, setHeld] = useState<string | null>(null);
  const isWaiting = held !== null;
  const shown = (keys: string) => keyNames(keys).join("+");

  const onKey = (event: KeyboardEvent) => {
    // The key that started the waiting may still be held.
    if (!isWaiting || event.repeat) {
      return;
    }
    const { keys, isComplete } = shortcutFrom(event);
    // Without a held key these still work as usual.
    if (keys === "Tab") {
      return;
    }
    event.preventDefault();
    if (keys === "Escape") {
      setHeld(null);
    } else if (isComplete && event.type === "keydown") {
      setHeld(null);
      onChange(keys);
    } else if (!isComplete) {
      setHeld(keys);
    }
  };

  return (
    <div className="flex shrink-0 items-center gap-2">
      <kbd
        role="status"
        className={`rounded-md px-2 py-1 font-sans text-[13px] ${
          isWaiting ? "text-muted" : "bg-hover font-medium"
        }`}
      >
        {isWaiting ? (held === "" ? t("Press the new keys…") : `${shown(held)}+…`) : shown(shortcut)}
      </kbd>
      <Button
        onClick={(event) => {
          // Space and Enter are keys for the shortcut, not clicks.
          if (!isWaiting || event.detail > 0) {
            setHeld(isWaiting ? null : "");
          }
        }}
        onKeyDown={onKey}
        onKeyUp={onKey}
        onBlur={() => setHeld(null)}
      >
        {t(isWaiting ? "Cancel" : "Change")}
      </Button>
    </div>
  );
}
