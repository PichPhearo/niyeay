import type { ReactNode } from "react";
import { Help } from "./Help";

interface Props {
  title: string;
  /** Films that show how it works, behind a button beside the title. */
  help?: ReactNode;
  /** Shown at the end of the title line. */
  action?: ReactNode;
  children: ReactNode;
}

/** The frame that all pages of the main window share. */
export function Page({ title, help, action, children }: Props) {
  return (
    <div className="mx-auto flex max-w-2xl flex-col px-6 py-8 sm:px-10">
      <header className="mb-6 flex min-h-8 flex-wrap items-center justify-between gap-x-4 gap-y-3">
        <div className="relative flex items-center gap-1">
          <h1 className="whitespace-nowrap text-xl font-semibold">{title}</h1>
          {help && <Help topic={title}>{help}</Help>}
        </div>
        {action}
      </header>
      {children}
    </div>
  );
}
