import type { Theme } from "../preferences/usePreferences";
import { descriptionId, titleId } from "./SettingRow";

const THEMES: [Theme, string][] = [
  ["system", "System"],
  ["light", "Light"],
  ["dark", "Dark"],
];

interface Props {
  /** The `id` of its `SettingRow`. */
  id: string;
  theme: Theme;
  onChange: (theme: Theme) => void;
}

export function ThemeChoice({ id, theme, onChange }: Props) {
  return (
    <div
      role="radiogroup"
      aria-labelledby={titleId(id)}
      aria-describedby={descriptionId(id)}
      className="flex shrink-0 rounded-lg p-0.5 ring-1 ring-line"
    >
      {THEMES.map(([value, label]) => (
        <label
          key={value}
          className="flex h-7 cursor-pointer select-none items-center rounded-md px-3 text-[13px] text-muted transition-colors hover:text-ink has-checked:bg-accent-soft has-checked:font-medium has-checked:text-ink has-focus-visible:outline-2 has-focus-visible:outline-accent"
        >
          <input
            type="radio"
            name={id}
            value={value}
            checked={value === theme}
            onChange={() => onChange(value)}
            className="sr-only"
          />
          {label}
        </label>
      ))}
    </div>
  );
}
