import type { ReactNode } from "react";

/** A long text that the user opens when they want to read it. */
export function Disclosure({ title, children }: { title: string; children: ReactNode }) {
  return (
    <details className="group border-b border-line last:border-b-0">
      <summary className="flex cursor-pointer select-none list-none items-center justify-between gap-4 rounded-md py-3 font-medium focus-visible:outline-2 focus-visible:outline-accent">
        {title}
        <svg
          viewBox="0 0 16 16"
          className="size-4 shrink-0 fill-none stroke-current stroke-[1.5] text-muted transition-transform duration-150 group-open:rotate-90 motion-reduce:transition-none"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d="m6 3.5 4.5 4.5L6 12.5" />
        </svg>
      </summary>
      <div className="flex select-text flex-col gap-3 pb-5 text-[13px] leading-5 text-muted wrap-anywhere">
        {children}
      </div>
    </details>
  );
}
