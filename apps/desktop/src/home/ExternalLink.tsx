import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import type { ReactNode } from "react";
import { useTexts } from "../language/LanguageProvider";

/** Keep in step with `Link` in `links.rs`, which knows the addresses. */
export type LinkName = "voiceModel" | "python" | "numPy" | "onnxRuntime" | "releases";

/** Opens a web page in the browser of the user. */
export function ExternalLink({ to, children }: { to: LinkName; children: ReactNode }) {
  const { t, message } = useTexts();
  const [error, setError] = useState<string | null>(null);

  const open = async () => {
    setError(null);
    try {
      await invoke("open_link", { link: to });
    } catch (reason) {
      setError(String(reason));
    }
  };

  return (
    <>
      <button
        type="button"
        role="link"
        title={t("Opens in your browser")}
        onClick={() => void open()}
        className="rounded-sm text-ink underline decoration-muted/50 underline-offset-3 transition-colors hover:decoration-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
      >
        {children}
        <svg
          viewBox="0 0 16 16"
          className="ml-1 inline size-3 fill-none stroke-current stroke-[1.75]"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d="M5 11 11.5 4.5M6 4.5h5.5V10" />
        </svg>
      </button>
      {error && (
        <span role="alert" className="ml-2 text-danger">
          {message(error)}
        </span>
      )}
    </>
  );
}
