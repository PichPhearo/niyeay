import { Button } from "../Button";
import { megabytes } from "../home/bytes";
import { useTexts } from "../language/LanguageProvider";
import { DownloadBar, DownloadStatus } from "../voice/DownloadProgress";
import { useVoiceDownload } from "../voice/useVoiceDownload";
import type { InstallState } from "../voice/useVoiceSetup";

interface Props {
  install: InstallState;
  downloadSize: number;
}

/** Offers the download of voice typing. The guide can go on meanwhile. */
export function VoiceDownload({ install, downloadSize }: Props) {
  const { t, message } = useTexts();
  const { error, start, cancel } = useVoiceDownload(install);
  const isIdle = install.stage === "idle";

  return (
    <div className="flex min-h-15 w-full max-w-md items-center justify-between gap-4 rounded-xl border border-line px-4 py-2 text-left">
      {isIdle ? (
        <>
          {error ? (
            <p role="alert" className="min-w-0 text-[13px] break-words text-danger">
              {message(error)}
            </p>
          ) : (
            <div>
              <p className="font-medium">{t("Voice typing needs one download")}</p>
              <p className="text-[13px] text-muted">{t("Then it works without the internet.")}</p>
            </div>
          )}
          <Button onClick={start}>
            {error ? t("Try again") : t("Download {size}", { size: megabytes(downloadSize) })}
          </Button>
        </>
      ) : (
        <>
          <div className="flex-1">
            <p id="welcome-download" className="mb-1.5 text-[13px] text-muted tabular-nums">
              <DownloadStatus install={install} downloadSize={downloadSize} />
            </p>
            <DownloadBar
              install={install}
              downloadSize={downloadSize}
              labelledBy="welcome-download"
            />
          </div>
          {install.stage === "downloading" && <Button onClick={cancel}>{t("Cancel")}</Button>}
        </>
      )}
    </div>
  );
}
