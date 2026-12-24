import { useTexts } from "../language/LanguageProvider";
import type { Text } from "../language/texts";
import type { Suggestion } from "./engine";

export const SUGGESTIONS_ID = "suggestions";
export const optionId = (index: number) => `suggestion-${index}`;

/** The marks are small and look alike. */
const SIGN_NAMES: Partial<Record<string, Text>> = {
  "។": "full stop",
  "៕": "end of the text",
  "ៗ": "say it twice",
  "៛": "riel",
};

interface Props {
  suggestions: Suggestion[];
  selected: number;
  onChoose: (index: number) => void;
}

/** The numbered words below the text: down the first column, then the second. */
export function SuggestionPanel({ suggestions, selected, onChoose }: Props) {
  const { t } = useTexts();
  // While a number is typed, the number keys belong to it.
  const hasKeys = suggestions.some((suggestion) => !suggestion.isSign);

  return (
    <ul
      id={SUGGESTIONS_ID}
      role="listbox"
      aria-label={t("Suggestions")}
      className="grid grid-flow-col grid-cols-2 grid-rows-3 gap-0.5"
    >
      {suggestions.map((suggestion, index) => {
        const isSelected = index === selected;
        const signName = SIGN_NAMES[suggestion.text];
        return (
          <li
            key={suggestion.isOriginal ? "original" : suggestion.text}
            id={optionId(index)}
            role="option"
            aria-selected={isSelected}
            title={suggestion.isOriginal ? t("Keep as typed") : suggestion.text}
            // Keeps the caret in the text while clicking.
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => onChoose(index)}
            className={`flex h-8 min-w-0 items-center gap-2 rounded-lg px-2 ${
              isSelected ? "bg-accent-soft" : "hover:bg-hover"
            }`}
          >
            {hasKeys && (
              <span
                className={`w-3 shrink-0 text-center text-[11px] font-semibold tabular-nums ${
                  isSelected ? "text-accent" : "text-muted"
                }`}
              >
                {index + 1}
              </span>
            )}
            {suggestion.isOriginal ? (
              <span className="truncate text-muted">
                <span className="sr-only">{t("Keep as typed")}: </span>
                {suggestion.text}
              </span>
            ) : (
              <span
                lang="km"
                className="truncate font-khmer text-[17px] leading-8"
              >
                {suggestion.text}
              </span>
            )}
            {signName && <span className="truncate text-xs text-muted">{t(signName)}</span>}
          </li>
        );
      })}
    </ul>
  );
}
