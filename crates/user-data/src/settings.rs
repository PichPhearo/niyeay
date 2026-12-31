use rusqlite::params;

use crate::{Error, Store};

const LANGUAGE: &str = "language";
const THEME: &str = "theme";
const SOUNDS: &str = "sounds";
const SHORTCUT: &str = "shortcut";
const MICROPHONE: &str = "microphone";
const TALK_SHORTCUT: &str = "talk shortcut";
const HOLD_TO_TALK: &str = "hold to talk";
const REMEMBER_PICKS: &str = "remember picks";
const KHMER_NUMBERS: &str = "khmer numbers";
const SENTENCE_MODEL: &str = "sentence model";
const USE_CORRECTIONS: &str = "use corrections";
const CONVERT_SHORTCUT: &str = "convert shortcut";
const CONVERT_IN_BOX: &str = "convert in box";
const WELCOMED: &str = "welcomed";
const CHECK_UPDATES: &str = "check updates";

/// The language of the menus and pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    English,
    Khmer,
}

impl Language {
    /// The usual short name, as in web pages.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Khmer => "km",
        }
    }

    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        [Self::English, Self::Khmer]
            .into_iter()
            .find(|language| language.name() == name)
    }
}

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
    pub language: Language,
    pub theme: Theme,
    /// Short sounds, for example when Niyeay starts to listen.
    pub sounds: bool,
    /// The keys that open Niyeay, such as `Ctrl+Alt+K`.
    pub shortcut: String,
    /// The name that the system gave the microphone, or `None` for its usual one.
    pub microphone: Option<String>,
    /// The keys that start voice typing.
    pub talk_shortcut: String,
    /// Listen while the keys are held. Otherwise they start and stop it.
    pub hold_to_talk: bool,
    /// Put words that the user picked before first.
    pub remember_picks: bool,
    /// Offer ១២៣ before 123.
    pub khmer_numbers: bool,
    /// Let a small AI model help to choose the words of a sentence.
    pub sentence_model: bool,
    /// Get words that were corrected for everybody once a day.
    pub use_corrections: bool,
    /// The keys that convert the selected text.
    pub convert_shortcut: String,
    /// Show the converted selection in the typing box instead of replacing it at
    /// once.
    pub convert_in_box: bool,
    /// The user has seen the guide for new users, or skipped it.
    pub welcomed: bool,
    /// Look for a newer version once a day.
    pub check_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::English,
            theme: Theme::System,
            sounds: true,
            shortcut: "Ctrl+Alt+K".to_owned(),
            microphone: None,
            talk_shortcut: "Ctrl+Alt+J".to_owned(),
            hold_to_talk: false,
            remember_picks: true,
            khmer_numbers: false,
            sentence_model: true,
            use_corrections: true,
            convert_shortcut: "Ctrl+Alt+L".to_owned(),
            convert_in_box: true,
            welcomed: false,
            check_updates: true,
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
                LANGUAGE => settings.language = Language::from_name(&value).unwrap_or_default(),
                THEME => settings.theme = Theme::from_name(&value).unwrap_or_default(),
                SOUNDS => settings.sounds = value.parse().unwrap_or(settings.sounds),
                SHORTCUT => settings.shortcut = value,
                MICROPHONE => settings.microphone = Some(value).filter(|id| !id.is_empty()),
                TALK_SHORTCUT => settings.talk_shortcut = value,
                CONVERT_SHORTCUT => settings.convert_shortcut = value,
                CONVERT_IN_BOX => {
                    settings.convert_in_box = value.parse().unwrap_or(settings.convert_in_box);
                }
                WELCOMED => settings.welcomed = value.parse().unwrap_or(settings.welcomed),
                CHECK_UPDATES => {
                    settings.check_updates = value.parse().unwrap_or(settings.check_updates);
                }
                HOLD_TO_TALK => {
                    settings.hold_to_talk = value.parse().unwrap_or(settings.hold_to_talk);
                }
                REMEMBER_PICKS => {
                    settings.remember_picks = value.parse().unwrap_or(settings.remember_picks);
                }
                KHMER_NUMBERS => {
                    settings.khmer_numbers = value.parse().unwrap_or(settings.khmer_numbers);
                }
                SENTENCE_MODEL => {
                    settings.sentence_model = value.parse().unwrap_or(settings.sentence_model);
                }
                USE_CORRECTIONS => {
                    settings.use_corrections = value.parse().unwrap_or(settings.use_corrections);
                }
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
            (LANGUAGE, settings.language.name()),
            (THEME, settings.theme.name()),
            (SOUNDS, name_of(settings.sounds)),
            (SHORTCUT, &settings.shortcut),
            (
                MICROPHONE,
                settings.microphone.as_deref().unwrap_or_default(),
            ),
            (TALK_SHORTCUT, &settings.talk_shortcut),
            (HOLD_TO_TALK, name_of(settings.hold_to_talk)),
            (REMEMBER_PICKS, name_of(settings.remember_picks)),
            (KHMER_NUMBERS, name_of(settings.khmer_numbers)),
            (SENTENCE_MODEL, name_of(settings.sentence_model)),
            (USE_CORRECTIONS, name_of(settings.use_corrections)),
            (CONVERT_SHORTCUT, &settings.convert_shortcut),
            (CONVERT_IN_BOX, name_of(settings.convert_in_box)),
            (WELCOMED, name_of(settings.welcomed)),
            (CHECK_UPDATES, name_of(settings.check_updates)),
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

/// What `parse` understands again.
fn name_of(is_on: bool) -> &'static str {
    if is_on { "true" } else { "false" }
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
    fn the_guide_is_only_new_once() {
        let mut store = Store::in_memory().unwrap();
        let mut settings = store.settings().unwrap();
        assert!(!settings.welcomed);
        settings.welcomed = true;
        store.save_settings(&settings).unwrap();
        assert!(store.settings().unwrap().welcomed);
    }

    #[test]
    fn unknown_values_do_no_harm() {
        let store = Store::in_memory().unwrap();
        let rows = "INSERT INTO settings VALUES
                    ('language', 'xx'), ('theme', 'pink'),
                    ('sounds', 'loud'), ('hold to talk', 'maybe'), ('from the future', '1')";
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
    fn names_can_be_read_again() {
        for language in [Language::English, Language::Khmer] {
            assert_eq!(Language::from_name(language.name()), Some(language));
        }
        for theme in [Theme::System, Theme::Light, Theme::Dark] {
            assert_eq!(Theme::from_name(theme.name()), Some(theme));
        }
    }
}
