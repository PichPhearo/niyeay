import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { Button } from "../Button";
import type { InstallState } from "../voice/useVoiceSetup";
import { ExternalLink } from "./ExternalLink";
import { megabytes, progressText } from "./bytes";
import { VOICE_MODEL } from "./voiceModel";

interface Props {
  install: InstallState;
  downloadSize: number;
}

/** Explains voice typing and downloads it when the user wants that. */
export function VoiceInstall({ install, downloadSize }: Props) {
  const [problem, setProblem] = useState<string | null>(null);
  const { stage, done } = install;
  const error = problem ?? install.error;

  const start = async () => {
    setProblem(null);
    try {
      await invoke("install_voice");
    } catch (reason) {
      setProblem(String(reason));
    }
  };

  return (
    <section aria-labelledby="install-title" className="max-w-prose leading-6">
      <h2 id="install-title" className="font-medium">
        Speak Khmer instead of typing
      </h2>
      <p className="mt-1 text-muted">
        Voice typing needs one download of {megabytes(downloadSize)}. After that it works without
        the internet, and your voice never leaves this computer.
      </p>
      <p className="mt-3 text-muted">
        AI model: <ExternalLink to="voiceModel">{VOICE_MODEL.name}</ExternalLink> by{" "}
        {VOICE_MODEL.author}, {VOICE_MODEL.license} license
      </p>
      {stage === "idle" ? (
        <>
          {error && (
            <p role="alert" className="mt-4 select-text text-danger">
              {error}
            </p>
          )}
          <div className="mt-5">
            <Button isMain onClick={() => void start()}>
              {error ? "Try again" : `Download ${megabytes(downloadSize)}`}
            </Button>
          </div>
        </>
      ) : (
        <div className="mt-5">
          <div
            role="progressbar"
            aria-labelledby="install-status"
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={Math.floor((done / downloadSize) * 100)}
            className="h-1.5 overflow-hidden rounded-full bg-accent-soft"
          >
            <div
              className="h-full origin-left rounded-full bg-accent transition-transform duration-150 ease-linear motion-reduce:transition-none"
              style={{ transform: `scaleX(${Math.min(1, done / downloadSize)})` }}
            />
          </div>
          <div className="mt-2 flex min-h-8 items-center justify-between gap-4">
            <p id="install-status" className="text-muted tabular-nums">
              {stage === "unpacking"
                ? "Installing…"
                : stage === "stopping"
                  ? "Stopping…"
                  : progressText(done, downloadSize)}
            </p>
            {stage === "downloading" && (
              <Button onClick={() => void invoke("cancel_voice_install")}>Cancel</Button>
            )}
          </div>
        </div>
      )}
      <p className="mt-6 text-[13px] leading-5 text-muted">
        The model runs with <ExternalLink to="python">Python</ExternalLink>,{" "}
        <ExternalLink to="numPy">NumPy</ExternalLink> and{" "}
        <ExternalLink to="onnxRuntime">ONNX Runtime</ExternalLink>. All files come from their
        makers, and Niyeay checks each one before it is used. You can close this window during the
        download.
      </p>
    </section>
  );
}
