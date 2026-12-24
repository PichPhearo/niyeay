//! Reads and writes key combinations such as `Ctrl+Alt+K`.

use tauri_plugin_global_shortcut::{Modifiers, Shortcut};

/// The names of the keys that are held, in the order in which they are shown.
const HELD: [(Modifiers, &str); 3] = [
    (Modifiers::CONTROL, "Ctrl"),
    (Modifiers::ALT, "Alt"),
    (Modifiers::SHIFT, "Shift"),
];

/// Understands what [`label`] returns, and the key names of a browser such as
/// `KeyK`. Errors are in words for the user.
pub fn parse(text: &str) -> Result<Shortcut, String> {
    let shortcut: Shortcut = text
        .parse()
        .map_err(|_| "This key cannot be used in a shortcut.".to_owned())?;
    let held = HELD.iter().filter(|(key, _)| shortcut.mods.contains(*key));
    // With only one, everyday keys such as Ctrl+C would stop working.
    if held.count() < 2 || shortcut.mods.contains(Modifiers::SUPER) {
        return Err("Hold two of Ctrl, Alt and Shift, and press one more key.".to_owned());
    }
    Ok(shortcut)
}

pub fn label(shortcut: &Shortcut) -> String {
    let held = HELD.iter().filter(|(key, _)| shortcut.mods.contains(*key));
    let mut names: Vec<&str> = held.map(|&(_, name)| name).collect();
    let key = shortcut.key.to_string();
    let short = key
        .strip_prefix("Key")
        .or_else(|| key.strip_prefix("Digit"));
    names.push(short.unwrap_or(&key));
    names.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_can_be_read_again() {
        for (text, expected) in [
            ("Ctrl+Alt+K", "Ctrl+Alt+K"),
            ("Shift+Ctrl+KeyJ", "Ctrl+Shift+J"),
            ("Alt+Shift+Digit1", "Alt+Shift+1"),
            ("Ctrl+Alt+Shift+Space", "Ctrl+Alt+Shift+Space"),
            ("Ctrl+Alt+F5", "Ctrl+Alt+F5"),
            ("Ctrl+Alt+Comma", "Ctrl+Alt+Comma"),
            ("Ctrl+Alt+ArrowUp", "Ctrl+Alt+ArrowUp"),
        ] {
            let shortcut = parse(text).unwrap();
            assert_eq!(label(&shortcut), expected);
            assert_eq!(parse(expected), Ok(shortcut));
        }
    }

    #[test]
    fn rejects_keys_that_other_programs_need() {
        for text in ["K", "Ctrl+C", "Alt+F4", "Shift+A", "Ctrl+Super+K"] {
            assert!(parse(text).unwrap_err().contains("two of"), "{text}");
        }
        for text in ["", "Ctrl+Alt", "Ctrl+Alt+", "Ctrl+Alt+K+L", "Ctrl+Alt+ខ"] {
            assert!(parse(text).unwrap_err().contains("cannot"), "{text}");
        }
    }
}
