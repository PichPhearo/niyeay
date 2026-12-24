/** The parts of a key press that make a shortcut. */
export interface KeyCombination {
  code: string;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
}

/** Keys that are held, not pressed as the last one. */
const HELD_CODES = /^(Control|Alt|Shift|Meta)(Left|Right)$/;

/**
 * The keys of a shortcut so far, such as `Ctrl+Alt`. `isComplete` tells whether
 * the last key is there. `shortcut.rs` decides whether it can be used.
 */
export function shortcutFrom(press: KeyCombination): { keys: string; isComplete: boolean } {
  const keys = [press.ctrlKey && "Ctrl", press.altKey && "Alt", press.shiftKey && "Shift"].filter(
    (key) => key !== false,
  );
  const isComplete = press.code !== "" && !HELD_CODES.test(press.code);
  if (isComplete) {
    keys.push(press.code);
  }
  return { keys: keys.join("+"), isComplete };
}
