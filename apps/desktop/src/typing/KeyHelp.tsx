/** The most important keys. Only the full window has space for them. */
export function KeyHelp({ shortcut }: { shortcut: string }) {
  const keys = [
    ["Space", "Use word"],
    ["Ctrl+Enter", "Insert"],
    [shortcut, "Open from any app"],
  ] as const;
  return (
    <dl className="flex h-full flex-wrap items-center justify-center gap-x-6 text-[13px]">
      {keys.map(([key, meaning]) => (
        <div key={key} className="flex items-center gap-2">
          <dt>
            <kbd className="rounded-md bg-hover px-1.5 py-0.5 font-sans text-[11px] font-medium text-ink">
              {key}
            </kbd>
          </dt>
          <dd className="text-muted">{meaning}</dd>
        </div>
      ))}
    </dl>
  );
}
