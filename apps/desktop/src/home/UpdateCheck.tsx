import { Button } from "../Button";
import { useTexts } from "../language/LanguageProvider";
import { useUpdate } from "./useUpdate";

/** Looks for a newer version now. If there is one, `UpdateNotice` offers it. */
export function UpdateCheck() {
  const { t, message } = useTexts();
  const { update, error, check } = useUpdate();
  // The notice shows the problems of an update that it offers.
  const problem = update?.version && !update.isPostponed ? null : error;

  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
      <Button disabled={update?.stage !== "idle"} onClick={check}>
        {t("Check for updates")}
      </Button>
      <p role="status" className={`text-[13px] ${problem ? "text-danger" : "text-muted"}`}>
        {update?.stage === "checking"
          ? t("Checking…")
          : problem
            ? message(problem)
            : update?.isNewest && t("You have the newest version.")}
      </p>
    </div>
  );
}
