import { Button } from "../Button";
import { useTexts } from "../language/LanguageProvider";
import { useInsertPermission } from "../window/useInsertPermission";

/** Opens the system settings, and shows when the user has allowed Niyeay there. */
export function PermissionStep() {
  const { t, message } = useTexts();
  const { isAllowed, ask, error } = useInsertPermission();
  if (isAllowed) {
    return (
      <p role="status" className="font-medium">
        ✓ {t("You have allowed this in the system settings.")}
      </p>
    );
  }
  return (
    <div className="flex flex-col items-center gap-2">
      <Button onClick={ask}>{t("Open the system settings")}</Button>
      {error && (
        <p role="alert" className="text-[13px] text-danger">
          {message(error)}
        </p>
      )}
    </div>
  );
}
