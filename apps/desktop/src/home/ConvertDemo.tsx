import "./ConvertDemo.css";

const LATIN = "knhom tov psar";
const KHMER = "ខ្ញុំទៅផ្សារ";

interface Props {
  /** The keys that convert selected text. */
  shortcut: string;
}

/** Plays both ways to convert selected text, side by side. */
export function ConvertDemo({ shortcut }: Props) {
  return (
    <div className="flex gap-3 max-[720px]:flex-col">
      <Scene
        kind="box"
        shortcut={shortcut}
        title="Show in box"
        text="Check the text and pick other words first. Then insert it."
      />
      <Scene
        kind="replace"
        shortcut={shortcut}
        title="Replace"
        text="Faster. It changes at once, with the first suggestion for each word."
      />
    </div>
  );
}

interface SceneProps extends Props {
  kind: "box" | "replace";
  title: string;
  text: string;
}

/** `ConvertDemo.css` moves the parts. Without animations it shows the result. */
function Scene({ kind, shortcut, title, text }: SceneProps) {
  return (
    // In a small window, the text is beside the film.
    <figure className="w-52 max-[720px]:flex max-[720px]:w-auto max-[720px]:gap-3">
      <div
        aria-hidden="true"
        className={`demo demo-${kind} relative h-33 w-52 shrink-0 select-none overflow-hidden rounded-lg bg-page font-khmer text-xs text-ink ring-1 ring-line`}
      >
        {/* Another program */}
        <div className="absolute inset-x-2 top-2 h-16 rounded-md bg-surface ring-1 ring-line">
          <div className="flex h-4 items-center gap-1 border-b border-line px-1.5">
            <i className="size-1 rounded-full bg-scroll" />
            <i className="size-1 rounded-full bg-scroll" />
            <i className="size-1 rounded-full bg-scroll" />
          </div>
        </div>
        <div className="absolute left-4 top-8 h-5 whitespace-nowrap leading-5">
          <span className="demo-selection absolute inset-0 origin-left rounded-xs bg-accent-soft" />
          <span className="demo-latin relative">{LATIN}</span>
          <span className="demo-khmer absolute left-0 top-0 text-[13px]">{KHMER}</span>
        </div>

        <kbd className="demo-keys absolute inset-x-0 bottom-4 mx-auto w-max rounded-md bg-surface px-2 py-1 font-sans text-[11px] font-medium ring-1 ring-line">
          {shortcut}
        </kbd>

        {kind === "box" && (
          <div className="demo-popup absolute bottom-2 left-11 flex h-9 w-37 items-center justify-between rounded-lg bg-surface pl-2.5 pr-1.5 shadow-floating">
            <span className="text-[13px]">{KHMER}</span>
            <span className="demo-insert grid size-5 place-items-center rounded-full bg-accent text-on-accent">
              <svg
                viewBox="0 0 16 16"
                className="size-3 fill-none stroke-current stroke-2"
                strokeLinecap="round"
                strokeLinejoin="round"
              >
                <path d="M8 13V3.5M4 7.25 8 3.25l4 4" />
              </svg>
            </span>
          </div>
        )}

        {/* As wide as the Latin text, so that 100% is its end. */}
        <div className="demo-cursor absolute left-4 top-8 h-5 whitespace-nowrap leading-5">
          <span className="invisible">{LATIN}</span>
          <svg viewBox="0 0 16 16" className="absolute left-0 top-2 size-4 overflow-visible">
            <path
              d="M1 1v11.5l3-2.8 2 4.6 2.2-1-2-4.5h4.1z"
              className="fill-ink stroke-surface"
              strokeLinejoin="round"
            />
          </svg>
        </div>
      </div>
      <figcaption className="mt-2 text-xs text-muted max-[720px]:mt-0 max-[720px]:w-32">
        <strong className="block text-[13px] font-medium text-ink">{title}</strong>
        {text}
      </figcaption>
    </figure>
  );
}
