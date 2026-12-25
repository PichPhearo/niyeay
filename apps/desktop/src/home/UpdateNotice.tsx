import { Button } from "../Button";
import { useTexts } from "../language/LanguageProvider";
import { progressText } from "./bytes";
import { useUpdate } from "./useUpdate";

/**
 * Offers a newer version in a notification over the corner of the page. It stays until
 * the user decides, and nothing is installed without a click.
 */
export function UpdateNotice() {
  const texts = useTexts();
  const { t, message } = texts;
  const { update, error, install, postpone } = useUpdate();
  const stage = update?.stage;

  if (!update?.version) {
    return null;
  }
  const { version, done, size } = update;
  // Stays on the page while hidden, so that it can leave the way it came.
  const isShown = stage !== "checking" && !update.isPostponed;

  return (
    <section
      aria-label={t("Update")}
      data-shown={isShown || undefined}
      className={`peer absolute bottom-4 right-4 z-20 w-80 max-w-[calc(100%-2rem)] rounded-2xl bg-surface p-4 shadow-floating transition-[translate,opacity,visibility] ease-grow motion-reduce:translate-y-0 ${
        isShown
          ? "duration-250 starting:translate-y-4 starting:opacity-0 motion-reduce:starting:translate-y-0"
          : "invisible translate-y-4 opacity-0 duration-150"
      }`}
    >
      <div role="status">
        <p className="font-medium">{t("Niyeay {version} is ready", { version })}</p>
        <p className={`mt-0.5 text-[13px] tabular-nums ${error ? "text-danger" : "text-muted"}`}>
          {stage === "installing"
            ? t("Installing…")
            : stage === "downloading"
              ? size
                ? progressText(done, size, texts)
                : t("Downloading…")
              : error
                ? message(error)
                : t("Niyeay closes for a moment and opens again. Your words and settings stay.")}
        </p>
      </div>
      {stage === "downloading" && size && (
        <div className="mt-3 h-1.5 overflow-hidden rounded-full bg-accent-soft" aria-hidden="true">
          <div
            className="h-full origin-left rounded-full bg-accent transition-transform duration-150 ease-linear motion-reduce:transition-none"
            style={{ transform: `scaleX(${Math.min(1, done / size)})` }}
          />
        </div>
      )}
      {(stage === "idle" || !isShown) && (
        <div className="mt-3 flex justify-end gap-2">
          <Button onClick={postpone}>{t("Later")}</Button>
          <Button isMain onClick={install}>
            {error ? t("Try again") : t("Update")}
          </Button>
        </div>
      )}
    </section>
  );
}
