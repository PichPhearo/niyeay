import { Button } from "../Button";
import { useTexts } from "../language/LanguageProvider";
import { useInsertPermission } from "../window/useInsertPermission";
import { SettingRow } from "./SettingRow";

/** On a Mac, Niyeay cannot insert text before the user allows it. */
export function InsertPermission() {
  const { t } = useTexts();
  const { isAllowed, ask, error } = useInsertPermission();
  return (
    <SettingRow
      id="insert-permission"
      title={t("Insert text into other apps")}
      description={t(
        isAllowed
          ? "You have allowed this in the system settings."
          : "macOS needs your permission for this. Open the system settings and turn on Niyeay under “Accessibility”.",
      )}
      error={error}
    >
      {isAllowed === false && (
        <Button isMain onClick={ask}>
          {t("Open the system settings")}
        </Button>
      )}
    </SettingRow>
  );
}
