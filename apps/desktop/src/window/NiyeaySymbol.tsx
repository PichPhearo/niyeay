/**
 * A speech bubble with a line of text and a typing cursor. "Niyeay" means "to speak".
 * `src-tauri/icons/icon.svg` has the same shape.
 */
export function NiyeaySymbol({ className }: { className: string }) {
  return (
    <svg
      viewBox="0 0 24 24"
      className={`fill-none stroke-current stroke-[1.75] ${className}`}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M6 4h12a3 3 0 0 1 3 3v7a3 3 0 0 1-3 3h-5.5L8 20.5V17H6a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3z" />
      <path d="M7.5 10.5h5M16 7.75v5.5" />
    </svg>
  );
}
