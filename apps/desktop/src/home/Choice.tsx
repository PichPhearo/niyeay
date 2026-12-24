import { descriptionId, titleId } from "./SettingRow";

interface Props<T extends string> {
  /** The `id` of its `SettingRow`. */
  id: string;
  /** Each value with its label. */
  options: readonly (readonly [T, string])[];
  value: T;
  onChange: (value: T) => void;
}

/** Lets the user choose one of a few options that are all visible. */
export function Choice<T extends string>({ id, options, value, onChange }: Props<T>) {
  return (
    <div
      role="radiogroup"
      aria-labelledby={titleId(id)}
      aria-describedby={descriptionId(id)}
      className="flex shrink-0 rounded-lg p-0.5 ring-1 ring-line"
    >
      {options.map(([option, label]) => (
        <label
          key={option}
          className="flex h-7 cursor-pointer select-none items-center rounded-md px-3 text-[13px] text-muted transition-colors hover:text-ink has-checked:bg-accent-soft has-checked:font-medium has-checked:text-ink has-focus-visible:outline-2 has-focus-visible:outline-accent"
        >
          <input
            type="radio"
            name={id}
            value={option}
            checked={option === value}
            onChange={() => onChange(option)}
            className="sr-only"
          />
          {label}
        </label>
      ))}
    </div>
  );
}
