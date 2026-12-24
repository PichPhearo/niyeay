import { useEffect, useId, useRef, useState } from "react";
import type { KeyboardEvent } from "react";
import { descriptionId, titleId } from "./SettingRow";

export interface Option {
  value: string;
  label: string;
  /** Shown smaller, below the label. */
  detail?: string;
}

interface Props {
  /** The `id` of its `SettingRow`. */
  id: string;
  options: Option[];
  value: string;
  onChange: (value: string) => void;
  /** Called when the list is about to be shown. */
  onOpen: () => void;
}

/**
 * A list to choose from. The list of a normal `select` is drawn by Windows. It
 * has its own colours and can be wider than the window.
 *
 * The focus stays on the button, which tells screen readers the active option.
 */
export function Select({ id, options, value, onChange, onOpen }: Props) {
  const listId = useId();
  const list = useRef<HTMLUListElement>(null);
  /** The option that Enter chooses, or `null` while the list is closed. */
  const [active, setActive] = useState<string | null>(null);
  const isOpen = active !== null;
  const chosen = options.find((option) => option.value === value);
  const activeIndex = options.findIndex((option) => option.value === active);
  const optionId = (index: number) => `${listId}-${index}`;

  useEffect(() => {
    if (isOpen) {
      list.current?.scrollIntoView({ block: "nearest" });
    }
  }, [isOpen]);

  useEffect(() => {
    list.current?.children[activeIndex]?.scrollIntoView({ block: "nearest" });
  }, [activeIndex]);

  const open = () => {
    onOpen();
    setActive(value);
  };

  const choose = (next: string) => {
    setActive(null);
    if (next !== value) {
      onChange(next);
    }
  };

  const moveTo = (index: number) => {
    const next = options[Math.min(Math.max(index, 0), options.length - 1)];
    if (next) {
      setActive(next.value);
    }
  };

  const onKeyDown = (event: KeyboardEvent) => {
    if (!isOpen) {
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        open();
      }
      return;
    }
    const actions: Record<string, () => void> = {
      ArrowDown: () => moveTo(activeIndex + 1),
      ArrowUp: () => moveTo(activeIndex - 1),
      Home: () => moveTo(0),
      End: () => moveTo(options.length - 1),
      Enter: () => choose(active),
      " ": () => choose(active),
      Escape: () => setActive(null),
    };
    const action = actions[event.key];
    if (action) {
      event.preventDefault();
      action();
    }
  };

  return (
    <div className="relative w-72 max-w-full">
      <button
        type="button"
        role="combobox"
        aria-labelledby={titleId(id)}
        aria-describedby={descriptionId(id)}
        aria-haspopup="listbox"
        aria-expanded={isOpen}
        aria-controls={isOpen ? listId : undefined}
        aria-activedescendant={activeIndex >= 0 ? optionId(activeIndex) : undefined}
        title={chosen?.detail ?? chosen?.label}
        onClick={() => (isOpen ? setActive(null) : open())}
        onKeyDown={onKeyDown}
        onBlur={() => setActive(null)}
        className="flex h-8 w-full items-center gap-2 rounded-lg bg-surface pl-3 pr-2 text-[13px] ring-1 ring-line transition-colors hover:bg-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent aria-expanded:bg-hover"
      >
        <span className="min-w-0 flex-1 truncate text-left">{chosen?.label}</span>
        <svg
          viewBox="0 0 16 16"
          className={`size-4 shrink-0 fill-none stroke-muted stroke-[1.5] transition-transform motion-reduce:transition-none ${
            isOpen ? "rotate-180" : ""
          }`}
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d="m4.5 6.5 3.5 3.5 3.5-3.5" />
        </svg>
      </button>
      {isOpen && (
        <ul
          ref={list}
          id={listId}
          role="listbox"
          aria-labelledby={titleId(id)}
          // Otherwise the button loses the focus, and the list closes too early.
          onMouseDown={(event) => event.preventDefault()}
          className="absolute inset-x-0 top-full z-10 mt-1.5 max-h-72 origin-top animate-pop scroll-my-3 overflow-y-auto rounded-xl bg-surface p-1 shadow-menu motion-reduce:animate-none"
        >
          {options.map((option, index) => (
            <li
              key={option.value}
              id={optionId(index)}
              role="option"
              aria-selected={option.value === value}
              onMouseMove={() => setActive(option.value)}
              onClick={() => choose(option.value)}
              className={`flex items-center gap-3 rounded-lg px-2.5 py-2 text-[13px] leading-[1.125rem] ${
                option.value === active ? "bg-hover" : ""
              }`}
            >
              <span className="min-w-0 flex-1 break-words">
                {option.label}
                {option.detail && <span className="block text-xs text-muted">{option.detail}</span>}
              </span>
              <svg
                viewBox="0 0 16 16"
                className={`size-4 shrink-0 fill-none stroke-current stroke-[1.75] ${
                  option.value === value ? "" : "invisible"
                }`}
                strokeLinecap="round"
                strokeLinejoin="round"
                aria-hidden="true"
              >
                <path d="m3.5 8.5 3 3 6-7" />
              </svg>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
