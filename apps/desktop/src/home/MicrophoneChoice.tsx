import { useTexts } from "../language/LanguageProvider";
import type { Microphone } from "../voice/useVoiceSetup";
import { Select } from "./Select";
import type { Option } from "./Select";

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
  const { t } = useTexts();
  const usual = microphones.find(({ isDefault }) => isDefault);
  const isMissing = chosen !== null && microphones.every((microphone) => microphone.id !== chosen);

  const options: Option[] = [
    { value: WINDOWS_DEFAULT, label: t("Windows default"), detail: usual?.name },
    ...microphones.map(({ id: value, name }) => ({ value, label: name })),
  ];
  if (isMissing) {
    options.push({ value: chosen, label: t("Your microphone"), detail: t("Not connected") });
  }

  return (
    <Select
      id={id}
      options={options}
      value={chosen ?? WINDOWS_DEFAULT}
      onChange={(value) => onChange(value === WINDOWS_DEFAULT ? null : value)}
      onOpen={onOpen}
    />
  );
}
