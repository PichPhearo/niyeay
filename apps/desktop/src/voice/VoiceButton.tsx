import { useTexts } from "../language/LanguageProvider";

interface Props {
  isRecording: boolean;
  /** The microphone is starting, or the recording is being turned into text. */
  isBusy: boolean;
  /** The keys that do the same. */
  shortcut?: string;
  onStart: () => void;
  onFinish: () => void;
}

/** Starts and stops a recording. */
export function VoiceButton({ isRecording, isBusy, shortcut, onStart, onFinish }: Props) {
  const { t } = useTexts();
  const label = t(isRecording ? "Stop and write" : isBusy ? "Please wait" : "Speak Khmer");

  return (
    <button
      type="button"
      aria-label={label}
      title={shortcut && !isBusy ? `${label} (${shortcut})` : label}
      aria-disabled={isBusy}
      // Keeps the caret in the text.
      onMouseDown={(event) => event.preventDefault()}
      onClick={isBusy ? undefined : isRecording ? onFinish : onStart}
      className={`grid size-8 shrink-0 place-items-center rounded-full transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none ${
        isRecording
          ? "bg-accent text-on-accent active:scale-95"
          : isBusy
            ? "cursor-default text-muted"
            : "text-ink hover:bg-hover active:scale-95"
      }`}
    >
      <svg
        viewBox="0 0 16 16"
        className={`size-4 fill-none stroke-current stroke-[1.5] ${isBusy ? "animate-spin motion-reduce:animate-none" : ""}`}
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
      >
        {isRecording ? (
          <rect x="4.5" y="4.5" width="7" height="7" rx="1.5" className="fill-current" />
        ) : isBusy ? (
          <path d="M8 2.5a5.5 5.5 0 1 1-5.5 5.5" />
        ) : (
          <path d="M8 2a2 2 0 0 0-2 2v3.5a2 2 0 0 0 4 0V4a2 2 0 0 0-2-2ZM3.75 7.5a4.25 4.25 0 0 0 8.5 0M8 11.75V14" />
        )}
      </svg>
    </button>
  );
}
