/** Whether Niyeay runs on a Mac. */
export const IS_MAC = navigator.userAgent.includes("Macintosh");

/**
 * Names the keys and the system as on a Mac. The texts and the saved shortcuts
 * always use the names of Windows, such as `Ctrl+Alt+K`.
 */
export function macNames(text: string): string {
  return (
    text
      // These two use another key there. Control with Enter opens a menu.
      .replace(/\bCtrl\+(Enter|V)\b/g, "Cmd+$1")
      .replace(/\bCtrl\b/g, "Control")
      .replace(/\bAlt\b/g, "Option")
      .replace(/\bWindows\b/g, "macOS")
  );
}

/** The keys of a shortcut, one by one, with the names on this keyboard. */
export function keyNames(shortcut: string): string[] {
  return (IS_MAC ? macNames(shortcut) : shortcut).split("+");
}
