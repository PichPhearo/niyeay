import type { ReactNode } from "react";
import { useTexts } from "../language/LanguageProvider";
import { Help } from "./Help";

interface Props {
  /** The control refers to these for screen readers. */
  id: string;
  title: string;
  description: ReactNode;
  /** Films that show how it works, behind a button beside the title. */
  help?: ReactNode;
  /** In English, as Rust sends it. */
  error?: string | null;
  children: ReactNode;
}

export const titleId = (id: string) => `${id}-title`;
export const descriptionId = (id: string) => `${id}-description`;

/** One setting: what it does, and its control. */
export function SettingRow({ id, title, description, help, error, children }: Props) {
  const { message } = useTexts();
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 border-b border-line py-4 last:border-b-0">
      <div className="min-w-48 flex-1">
        <div className="relative flex items-center gap-1">
          <h2 id={titleId(id)} className="font-medium">
            {title}
          </h2>
          {help && <Help topic={title}>{help}</Help>}
        </div>
        <p id={descriptionId(id)} className="mt-0.5 text-[13px] text-muted">
          {description}
        </p>
        {error && (
          <p role="alert" className="mt-1 text-[13px] text-danger">
            {message(error)}
          </p>
        )}
      </div>
      {children}
    </div>
  );
}
