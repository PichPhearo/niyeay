import { keyNames } from "../system";

/** A shortcut such as `Ctrl+Alt+K`, drawn as keys. */
export function Keys({ shortcut, isLarge = false }: { shortcut: string; isLarge?: boolean }) {
  return (
    <span className="flex shrink-0 items-center gap-1.5">
      {keyNames(shortcut).map((key) => (
        <kbd
          key={key}
          className={`grid place-items-center rounded-lg border border-b-[3px] border-line bg-surface font-sans font-semibold ${
            isLarge ? "h-11 min-w-11 px-3 text-base" : "h-7 min-w-7 px-2 text-xs"
          }`}
        >
          {key}
        </kbd>
      ))}
    </span>
  );
}
