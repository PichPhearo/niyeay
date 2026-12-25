import { LANGUAGES } from "../language/languages";
import type { Language } from "../language/texts";

interface Props {
  value: Language;
  onChange: (language: Language) => void;
}

/** Two large buttons. Everybody finds their own language. */
export function LanguageStep({ value, onChange }: Props) {
  return (
    <div role="radiogroup" aria-labelledby="welcome-title" className="grid w-full max-w-sm grid-cols-2 gap-3">
      {LANGUAGES.map(([language, name]) => (
        <label
          key={language}
          lang={language}
          className="flex h-14 cursor-pointer select-none items-center justify-center rounded-xl text-base font-medium ring-1 ring-line transition-colors hover:bg-hover has-checked:bg-accent has-checked:text-on-accent has-checked:ring-accent has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-accent motion-reduce:transition-none"
        >
          <input
            type="radio"
            name="welcome-language"
            value={language}
            checked={language === value}
            onChange={() => onChange(language)}
            className="sr-only"
          />
          {name}
        </label>
      ))}
    </div>
  );
}
