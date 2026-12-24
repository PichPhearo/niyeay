import type { Microphone } from "../voice/useVoiceSetup";
import { descriptionId, titleId } from "./SettingRow";

/** Not an `id` of a microphone. */
const WINDOWS_DEFAULT = "";

interface Props {
  /** The `id` of its `SettingRow`. */
  id: string;
  microphones: Microphone[];
  /** `null` for the microphone that Windows uses. */
  chosen: string | null;
  onChange: (id: string | null) => void;
  /** Called before the list is shown. */
  onOpen: () => void;
}

export function MicrophoneChoice({ id, microphones, chosen, onChange, onOpen }: Props) {
  const usual = microphones.find(({ isDefault }) => isDefault);
  const isMissing = chosen !== null && microphones.every((microphone) => microphone.id !== chosen);

  return (
    <select
      aria-labelledby={titleId(id)}
      aria-describedby={descriptionId(id)}
      value={chosen ?? WINDOWS_DEFAULT}
      onFocus={onOpen}
      onChange={({ target }) =>
        onChange(target.value === WINDOWS_DEFAULT ? null : target.value)
      }
      className="h-8 w-64 max-w-full cursor-pointer truncate rounded-lg bg-surface px-2 text-[13px] text-ink ring-1 ring-line transition-colors hover:bg-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
    >
      <option value={WINDOWS_DEFAULT}>
        {usual ? `Windows default: ${usual.name}` : "Windows default"}
      </option>
      {microphones.map(({ id: value, name }) => (
        <option key={value} value={value}>
          {name}
        </option>
      ))}
      {isMissing && <option value={chosen}>Your microphone (not connected)</option>}
    </select>
  );
}
