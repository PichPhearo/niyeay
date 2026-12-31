import { progressText } from "../home/bytes";
import { useTexts } from "../language/LanguageProvider";
import type { InstallState } from "./useVoiceSetup";

interface Props {
  install: InstallState;
  downloadSize: number;
  /** The id of the element with the {@link DownloadStatus}. */
  labelledBy: string;
}

/** A bar that fills while voice typing is downloaded. */
export function DownloadBar({ install, downloadSize, labelledBy }: Props) {
  const part = Math.min(1, install.done / downloadSize);
  return (
    <div
      role="progressbar"
      aria-labelledby={labelledBy}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.floor(part * 100)}
      className="h-1.5 overflow-hidden rounded-full bg-accent-soft"
    >
      <div
        className="h-full origin-left rounded-full bg-accent transition-transform duration-150 ease-linear motion-reduce:transition-none"
        style={{ transform: `scaleX(${part})` }}
      />
    </div>
  );
}

/** What the download does now, such as `12 of 424 MB`. */
export function DownloadStatus({ install, downloadSize }: Omit<Props, "labelledBy">) {
  const texts = useTexts();
  switch (install.stage) {
    case "unpacking":
      return texts.t("Installing…");
    case "stopping":
      return texts.t("Stopping…");
    default:
      return progressText(install.done, downloadSize, texts);
  }
}
