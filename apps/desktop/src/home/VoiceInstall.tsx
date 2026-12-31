import { Button } from "../Button";
import { Phrase, useTexts } from "../language/LanguageProvider";
import { DownloadBar, DownloadStatus } from "../voice/DownloadProgress";
import { useVoiceDownload } from "../voice/useVoiceDownload";
import type { InstallState } from "../voice/useVoiceSetup";
import { ExternalLink } from "./ExternalLink";
import { Help } from "./Help";
import { megabytes } from "./bytes";
import { ModelFilm } from "./films/VoiceFilms";
import { VOICE_MODEL } from "./voiceModel";

interface Props {
  install: InstallState;
  downloadSize: number;
}

/** Explains voice typing and downloads it when the user wants that. */
export function VoiceInstall({ install, downloadSize }: Props) {
  const { t, message } = useTexts();
  const { error, start, cancel } = useVoiceDownload(install);

  return (
    <section aria-labelledby="install-title" className="max-w-prose leading-6">
      <div className="relative flex items-center gap-1">
        <h2 id="install-title" className="font-medium">
          {t("Speak Khmer instead of typing")}
        </h2>
        <Help topic={t("Voice typing")}>
          <ModelFilm />
        </Help>
      </div>
      <p className="mt-1 text-muted">
        {t(
          "Voice typing needs one download of {size}. After that it works without the internet, and your voice never leaves this computer.",
          { size: megabytes(downloadSize) },
        )}
      </p>
      <p className="mt-3 text-muted">
        <Phrase
          text="AI model: {model} by {author}, {license} license"
          parts={{
            model: <ExternalLink to="voiceModel">{VOICE_MODEL.name}</ExternalLink>,
            author: VOICE_MODEL.author,
            license: VOICE_MODEL.license,
          }}
        />
      </p>
      {install.stage === "idle" ? (
        <>
          {error && (
            <p role="alert" className="mt-4 select-text text-danger">
              {message(error)}
            </p>
          )}
          <div className="mt-5">
            <Button isMain onClick={start}>
              {error
                ? t("Try again")
                : t("Download {size}", { size: megabytes(downloadSize) })}
            </Button>
          </div>
        </>
      ) : (
        <div className="mt-5">
          <DownloadBar
            install={install}
            downloadSize={downloadSize}
            labelledBy="install-status"
          />
          <div className="mt-2 flex min-h-8 items-center justify-between gap-4">
            <p id="install-status" className="text-muted tabular-nums">
              <DownloadStatus install={install} downloadSize={downloadSize} />
            </p>
            {install.stage === "downloading" && <Button onClick={cancel}>{t("Cancel")}</Button>}
          </div>
        </div>
      )}
      <p className="mt-6 text-[13px] leading-5 text-muted">
        <Phrase
          text="The model runs with {python}, {numPy} and {onnxRuntime}. All files come from their makers, and Niyeay checks each one before it is used. You can close this window during the download."
          parts={{
            python: <ExternalLink to="python">Python</ExternalLink>,
            numPy: <ExternalLink to="numPy">NumPy</ExternalLink>,
            onnxRuntime: <ExternalLink to="onnxRuntime">ONNX Runtime</ExternalLink>,
          }}
        />
      </p>
    </section>
  );
}
