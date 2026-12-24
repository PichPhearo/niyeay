import { descriptionId, titleId } from "./SettingRow";

interface Props {
  /** The `id` of its `SettingRow`. */
  id: string;
  isOn: boolean;
  disabled?: boolean;
  onChange: (isOn: boolean) => void;
}

export function Switch({ id, isOn, disabled, onChange }: Props) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={isOn}
      aria-labelledby={titleId(id)}
      aria-describedby={descriptionId(id)}
      disabled={disabled}
      onClick={() => onChange(!isOn)}
      className={`flex h-6 w-10 shrink-0 items-center rounded-full p-0.5 ring-1 ring-inset transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:opacity-40 motion-reduce:transition-none ${
        isOn ? "bg-accent ring-accent" : "bg-hover ring-line"
      }`}
    >
      <span
        className={`size-4 rounded-full transition duration-150 ease-out motion-reduce:transition-none ${
          isOn ? "translate-x-[18px] bg-on-accent" : "translate-x-0.5 bg-muted"
        }`}
      />
    </button>
  );
}
