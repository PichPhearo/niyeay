use std::{fmt, io};

use niyeay_dictionary::OwnWordError;

/// Why something could not be read or saved, in words for the user.
#[derive(Debug)]
pub enum Error {
    /// The word itself is not acceptable.
    Word(OwnWordError),
    /// Another word already uses these letters.
    AlreadyThere(String),
    /// The word was deleted in the meantime.
    NotFound,
    /// A newer Niyeay wrote the file. Changing it could destroy something.
    TooNew,
    /// The folder for the file could not be made.
    Folder(io::Error),
    Database(rusqlite::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Word(error) => error.fmt(f),
            Self::AlreadyThere(latin) => write!(
                f,
                "\"{latin}\" is already in your words. Edit it to add another Khmer word."
            ),
            Self::NotFound => write!(f, "This word is no longer there."),
            Self::TooNew => write!(f, "Your data was saved by a newer version of Niyeay."),
            Self::Folder(error) => write!(f, "The folder for your data could not be made: {error}"),
            Self::Database(error) => write!(f, "Your data could not be read or saved: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Word(error) => Some(error),
            Self::Folder(error) => Some(error),
            Self::Database(error) => Some(error),
            _ => None,
        }
    }
}

impl From<OwnWordError> for Error {
    fn from(error: OwnWordError) -> Self {
        Self::Word(error)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error)
    }
}
