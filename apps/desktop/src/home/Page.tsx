import type { ReactNode } from "react";

interface Props {
  title: string;
  /** Shown beside the title. */
  action?: ReactNode;
  children: ReactNode;
}

/** The frame that all pages of the main window share. */
export function Page({ title, action, children }: Props) {
  return (
    <div className="mx-auto flex max-w-2xl flex-col px-6 py-8 sm:px-10">
      <header className="mb-6 flex min-h-8 items-center justify-between gap-4">
        <h1 className="text-xl font-semibold">{title}</h1>
        {action}
      </header>
      {children}
    </div>
  );
}
