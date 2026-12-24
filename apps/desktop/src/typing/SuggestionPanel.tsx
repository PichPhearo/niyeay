import type { Suggestion } from "./engine";

export const SUGGESTIONS_ID = "suggestions";
export const optionId = (index: number) => `suggestion-${index}`;

interface Props {
  suggestions: Suggestion[];
  selected: number;
  onChoose: (index: number) => void;
}

/** The numbered words below the text: down the first column, then the second. */
export function SuggestionPanel({ suggestions, selected, onChoose }: Props) {
  return (
    <ul
      id={SUGGESTIONS_ID}
      role="listbox"
      aria-label="Suggestions"
      className="grid grid-flow-col grid-cols-2 grid-rows-3 gap-1 box:gap-0.5"
    >
      {suggestions.map((suggestion, index) => {
        const isSelected = index === selected;
        return (
          <li
            key={suggestion.isOriginal ? "original" : suggestion.text}
            id={optionId(index)}
            role="option"
            aria-selected={isSelected}
            title={suggestion.isOriginal ? "Keep as typed" : suggestion.text}
            // Keeps the caret in the text while clicking.
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => onChoose(index)}
            className={`flex h-10 min-w-0 items-center gap-2.5 rounded-lg px-3 box:h-8 box:gap-2 box:px-2 ${
              isSelected ? "bg-accent-soft" : "hover:bg-hover"
            }`}
          >
            <span
              className={`w-3 shrink-0 text-center text-[11px] font-semibold tabular-nums ${
                isSelected ? "text-accent" : "text-muted"
              }`}
            >
              {index + 1}
            </span>
            {suggestion.isOriginal ? (
              <span className="truncate text-muted">
                <span className="sr-only">Keep as typed: </span>
                {suggestion.text}
              </span>
            ) : (
              <span
                lang="km"
                className="truncate font-khmer text-xl leading-10 box:text-[17px] box:leading-8"
              >
                {suggestion.text}
              </span>
            )}
          </li>
        );
      })}
    </ul>
  );
}
