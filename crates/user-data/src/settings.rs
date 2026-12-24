use rusqlite::params;

use crate::{Error, Store};

const THEME: &str = "theme";
const SOUNDS: &str = "sounds";
const SHORTCUT: &str = "shortcut";
const MICROPHONE: &str = "microphone";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    /// The same as Windows.
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        [Self::System, Self::Light, Self::Dark]
            .into_iter()
            .find(|theme| theme.name() == name)
    }
}

/// What the user chose in the settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub theme: Theme,
    /// Short sounds, for example when Niyeay starts to listen.
    pub sounds: bool,
    /// The keys that open Niyeay, such as `Ctrl+Alt+K`.
    pub shortcut: String,
    /// The name that the system gave the microphone, or `None` for its usual one.
    pub microphone: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            sounds: true,
            shortcut: "Ctrl+Alt+K".to_owned(),
            microphone: None,
        }
    }
}

impl Store {
    /// Settings that were never saved, or that this version does not know, have
    /// their usual value.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be read.
    pub fn settings(&self) -> Result<Settings, Error> {
        let mut settings = Settings::default();
        let mut query = self
            .connection
            .prepare("SELECT name, value FROM settings")?;
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            let (name, value): (String, String) = (row.get(0)?, row.get(1)?);
            match name.as_str() {
                THEME => settings.theme = Theme::from_name(&value).unwrap_or_default(),
                SOUNDS => settings.sounds = value.parse().unwrap_or(settings.sounds),
                SHORTCUT => settings.shortcut = value,
                MICROPHONE => settings.microphone = Some(value).filter(|id| !id.is_empty()),
                _ => {}
            }
        }
        Ok(settings)
    }

    /// # Errors
    ///
    /// Fails when the file cannot be written. Then nothing is changed.
    pub fn save_settings(&mut self, settings: &Settings) -> Result<(), Error> {
        let change = self.connection.transaction()?;
        for (name, value) in [
            (THEME, settings.theme.name()),
            (SOUNDS, if settings.sounds { "true" } else { "false" }),
            (SHORTCUT, &settings.shortcut),
            (
                MICROPHONE,
                settings.microphone.as_deref().unwrap_or_default(),
            ),
        ] {
            change.execute(
                "INSERT INTO settings (name, value) VALUES (?1, ?2)
                 ON CONFLICT (name) DO UPDATE SET value = excluded.value",
                params![name, value],
            )?;
        }
        Ok(change.commit()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_with_the_usual_settings() {
        let store = Store::in_memory().unwrap();
        assert_eq!(store.settings().unwrap(), Settings::default());
    }

    #[test]
    fn unknown_values_do_no_harm() {
        let store = Store::in_memory().unwrap();
        let rows = "INSERT INTO settings VALUES
                    ('theme', 'pink'), ('sounds', 'loud'), ('from the future', '1')";
        store.connection.execute(rows, []).unwrap();
        assert_eq!(store.settings().unwrap(), Settings::default());
    }

    #[test]
    fn the_usual_microphone_can_be_chosen_again() {
        let mut store = Store::in_memory().unwrap();
        let mut settings = Settings::default();
        for microphone in [Some("wasapi:{1}".to_owned()), None] {
            settings.microphone = microphone;
            store.save_settings(&settings).unwrap();
            assert_eq!(store.settings().unwrap(), settings);
        }
    }

    #[test]
    fn theme_names_can_be_read_again() {
        for theme in [Theme::System, Theme::Light, Theme::Dark] {
            assert_eq!(Theme::from_name(theme.name()), Some(theme));
        }
    }
}
