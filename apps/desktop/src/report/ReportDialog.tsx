import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import type { FormEvent } from "react";
import { Button } from "../Button";
import { WindowBar } from "../home/WindowBar";
import { useTexts } from "../language/LanguageProvider";
import { IS_MAC } from "../system";
import { reportText } from "./report";
import { useConverted } from "./useConverted";

/** Enough for a sentence. */
const MAX_LETTERS = 200;

const FIELD =
  "h-10 w-full min-w-0 rounded-lg bg-page px-3 outline-none ring-1 ring-line transition-shadow placeholder:text-muted focus:ring-2 focus:ring-accent";

/** Reports a word that Niyeay writes wrong. The user sees the whole message first. */
export function ReportDialog({ onClose }: { onClose: () => void }) {
  const { t, message } = useTexts();
  const dialog = useRef<HTMLDialogElement>(null);
  const firstField = useRef<HTMLInputElement>(null);
  const [typed, setTyped] = useState("");
  const [wanted, setWanted] = useState("");
  const [version, setVersion] = useState("");
  const [stage, setStage] = useState<"writing" | "sending" | "sent">("writing");
  const [problem, setProblem] = useState<string | null>(null);
  const converted = useConverted(typed.trim());
  const error = problem ?? converted.error;
  const isComplete = converted.text !== "" && wanted.trim() !== "";
  const report = reportText(
    { typed, written: converted.text, wanted },
    `Niyeay ${version}, ${IS_MAC ? "Mac" : "Windows"}`,
  );

  useEffect(() => {
    dialog.current?.showModal();
    // Otherwise a button of the window bar would have the focus.
    firstField.current?.focus();
    getVersion().then(setVersion, () => undefined);
  }, []);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setProblem(null);
    setStage("sending");
    try {
      await invoke("send_report", { text: report });
      setStage("sent");
    } catch (reason) {
      setProblem(String(reason));
      setStage("writing");
    }
  };

  return (
    <dialog
      ref={dialog}
      aria-labelledby="report-title"
      onClose={onClose}
      className="m-auto max-h-[calc(100vh-5.5rem)] w-[min(27rem,calc(100vw-2rem))] animate-fade overflow-y-auto rounded-2xl bg-surface p-6 text-sm text-ink shadow-dialog backdrop:animate-fade backdrop:bg-black/40 motion-reduce:animate-none motion-reduce:backdrop:animate-none"
    >
      {/* An open dialog blocks the rest of the page, but not the window itself. */}
      <div className="fixed inset-x-0 top-0">
        <WindowBar />
      </div>
      <form
        onSubmit={(event) => void submit(event)}
        onInput={() => {
          // This is another report.
          setStage("writing");
          setProblem(null);
        }}
        className="flex flex-col gap-4"
      >
        <div>
          <h2 id="report-title" className="text-base font-semibold">
            {t("Report a wrong word")}
          </h2>
          <p className="mt-1 leading-6 text-muted">
            {t("Tell us, and we can correct it for everybody in a new version.")}
          </p>
        </div>
        <label className="flex flex-col gap-1.5">
          <span className="font-medium">{t("What I typed")}</span>
          <input
            ref={firstField}
            value={typed}
            onChange={(event) => setTyped(event.target.value)}
            readOnly={stage === "sending"}
            maxLength={MAX_LETTERS}
            spellCheck={false}
            autoComplete="off"
            placeholder={t("Latin letters, like knhom")}
            className={FIELD}
          />
        </label>
        <label className="flex flex-col gap-1.5">
          <span className="font-medium">{t("What it should be")}</span>
          <input
            value={wanted}
            onChange={(event) => setWanted(event.target.value)}
            readOnly={stage === "sending"}
            maxLength={MAX_LETTERS}
            spellCheck={false}
            autoComplete="off"
            placeholder={t("In Khmer, or explain it")}
            className={`${FIELD} font-khmer`}
          />
        </label>
        <div className="flex flex-col gap-1.5">
          <h3 className="font-medium">{t("Your message")}</h3>
          <p
            aria-live="polite"
            className="select-text rounded-lg border border-line px-3 py-2 font-khmer leading-6 break-words whitespace-pre-wrap text-muted"
          >
            {report}
          </p>
          {error ? (
            <p role="alert" className="text-[13px] leading-5 text-danger">
              {message(error)}
            </p>
          ) : (
            <p
              role="status"
              className={`text-[13px] leading-5 ${stage === "sent" ? "font-medium" : "text-muted"}`}
            >
              {stage === "sent"
                ? `✓ ${t("Sent. Thank you!")}`
                : t("Only this message is sent to the makers of Niyeay, without your name.")}
            </p>
          )}
        </div>
        <div className="flex justify-end gap-2">
          <Button onClick={onClose}>{t(stage === "sent" ? "Close" : "Cancel")}</Button>
          <Button isMain type="submit" disabled={!isComplete || stage !== "writing"}>
            {t(stage === "sending" ? "Sending…" : "Send")}
          </Button>
        </div>
      </form>
    </dialog>
  );
}
