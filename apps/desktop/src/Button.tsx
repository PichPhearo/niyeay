import type { ComponentProps } from "react";

interface Props extends Omit<ComponentProps<"button">, "className"> {
  /** Black, for the one thing that the user most likely wants. */
  isMain?: boolean;
}

export function Button({ isMain = false, type = "button", ...props }: Props) {
  return (
    <button
      {...props}
      type={type}
      className={`h-8 shrink-0 rounded-lg px-3 text-[13px] font-medium transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none ${
        isMain
          ? "bg-accent text-on-accent hover:opacity-85 disabled:opacity-40"
          : "bg-surface text-ink ring-1 ring-line hover:bg-hover disabled:text-muted disabled:hover:bg-surface"
      }`}
    />
  );
}
