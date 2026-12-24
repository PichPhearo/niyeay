import type { ReactNode } from "react";

interface Props {
  title: string;
  onDrag: () => void;
  onFullWindow: () => void;
  onClose: () => void;
}

/** The top of the typing box. It moves the box, like a title bar. */
export function BoxHeader({ title, onDrag, onFullWindow, onClose }: Props) {
  return (
    <header
      onPointerDown={(event) => {
        const isOnButton = (event.target as Element).closest("button") !== null;
        if (event.button === 0 && !isOnButton) {
          // Keeps the caret in the text.
          event.preventDefault();
          onDrag();
        }
      }}
      onMouseDown={(event) => event.preventDefault()}
      className="flex h-8 shrink-0 cursor-move select-none items-center gap-0.5 pl-3 pr-1 text-xs text-muted"
    >
      <p role="status" title={title} className="mr-auto truncate">
        {title}
      </p>
      <HeaderButton label="Full window" onClick={onFullWindow}>
        <path d="M9.5 3h3.5v3.5M13 3 9 7M6.5 13H3V9.5M3 13l4-4" />
      </HeaderButton>
      <HeaderButton label="Close to icon" onClick={onClose}>
        <path d="m4 6 4 4 4-4" />
      </HeaderButton>
    </header>
  );
}

interface HeaderButtonProps {
  label: string;
  onClick: () => void;
  children: ReactNode;
}

function HeaderButton({ label, onClick, children }: HeaderButtonProps) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onClick}
      className="grid size-6 shrink-0 place-items-center rounded-md text-muted transition-colors hover:bg-hover hover:text-ink focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent"
    >
      <svg viewBox="0 0 16 16" className="size-3.5 fill-none stroke-current stroke-[1.5]" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
        {children}
      </svg>
    </button>
  );
}
