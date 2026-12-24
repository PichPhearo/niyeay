import type { ReactNode } from "react";
import { NiyeaySymbol } from "../window/NiyeaySymbol";

export type PageName = "general" | "words" | "voice" | "about";

const ITEMS: { page: PageName; label: string; icon: ReactNode }[] = [
  {
    page: "general",
    label: "General",
    icon: (
      <>
        <path d="M2.5 5h5.25M11.25 5h2.25M2.5 11h2.25M8.25 11h5.25" />
        <circle cx="9.5" cy="5" r="1.75" />
        <circle cx="6.5" cy="11" r="1.75" />
      </>
    ),
  },
  {
    page: "words",
    label: "My Words",
    icon: (
      <path d="M8 4.5C7 3.5 5.5 3 2.5 3v9c3 0 4.5.5 5.5 1.5 1-1 2.5-1.5 5.5-1.5V3c-3 0-4.5.5-5.5 1.5Zm0 0v9" />
    ),
  },
  {
    page: "voice",
    label: "Voice",
    icon: (
      <path d="M8 2a2 2 0 0 0-2 2v3.5a2 2 0 0 0 4 0V4a2 2 0 0 0-2-2ZM3.75 7.5a4.25 4.25 0 0 0 8.5 0M8 11.75V14" />
    ),
  },
  {
    page: "about",
    label: "About",
    icon: (
      <>
        <circle cx="8" cy="8" r="5.75" />
        <path d="M8 7.5v3.25M8 5.25v.01" />
      </>
    ),
  },
];

interface Props {
  page: PageName;
  onSelect: (page: PageName) => void;
}

/** The pages of the main window. A narrow window only shows the symbols. */
export function Sidebar({ page, onSelect }: Props) {
  return (
    <nav
      aria-label="Pages"
      className="flex w-14 shrink-0 select-none flex-col gap-1 p-2 sm:w-52 sm:p-3"
    >
      <div className="mb-3 flex h-10 items-center gap-2.5 px-2 sm:px-2.5">
        <NiyeaySymbol className="size-6 shrink-0" />
        <span className="hidden text-[15px] font-semibold sm:inline">Niyeay</span>
      </div>
      {ITEMS.map(({ page: name, label, icon }) => (
        <button
          key={name}
          type="button"
          aria-current={name === page ? "page" : undefined}
          aria-label={label}
          title={label}
          onClick={() => onSelect(name)}
          className={`flex h-9 items-center gap-2.5 rounded-lg px-3 transition-colors focus-visible:outline-2 focus-visible:outline-accent sm:px-2.5 ${
            name === page ? "bg-accent-soft font-medium" : "text-muted hover:bg-hover hover:text-ink"
          }`}
        >
          <svg
            viewBox="0 0 16 16"
            className="size-4 shrink-0 fill-none stroke-current stroke-[1.5]"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            {icon}
          </svg>
          <span className="hidden sm:inline">{label}</span>
        </button>
      ))}
    </nav>
  );
}
