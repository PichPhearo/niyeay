import { useTexts } from "../language/LanguageProvider";

interface Props {
  /** The program that gets the text. */
  target: string;
  disabled: boolean;
  onClick: () => void;
}

/** Does the same as Ctrl+Enter, or Cmd+Enter on a Mac. */
export function InsertButton({ target, disabled, onClick }: Props) {
  const { t } = useTexts();
  const label = t("Insert into {app} (Ctrl+Enter)", { app: target });
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      disabled={disabled}
      // Keeps the caret in the text.
      onMouseDown={(event) => event.preventDefault()}
      onClick={onClick}
      className="grid size-8 shrink-0 place-items-center rounded-full bg-accent text-on-accent transition active:scale-95 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:bg-hover disabled:text-muted motion-reduce:transition-none"
    >
      <svg
        viewBox="0 0 16 16"
        className="size-4 fill-none stroke-current stroke-[1.75]"
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
      >
        <path d="M8 13V3.5M4 7.25 8 3.25l4 4" />
      </svg>
    </button>
  );
}
