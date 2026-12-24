//! Remembers where the icon was when Niyeay closes.
//!
//! Losing this file is harmless, so problems are only written to the log.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, PhysicalPosition};

const FILE: &str = "window.json";

#[derive(Debug, Serialize, Deserialize)]
struct SavedPlace {
    /// The top left corner of the icon, in pixels.
    icon: PhysicalPosition<i32>,
}

pub fn load(app: &AppHandle) -> Option<PhysicalPosition<i32>> {
    match read(&file(app)?) {
        Ok(place) => place,
        Err(error) => {
            eprintln!("The place of the icon could not be read: {error}");
            None
        }
    }
}

pub fn save(app: &AppHandle, icon: PhysicalPosition<i32>) {
    if let Some(path) = file(app)
        && let Err(error) = write(&path, icon)
    {
        eprintln!("The place of the icon could not be saved: {error}");
    }
}

fn file(app: &AppHandle) -> Option<PathBuf> {
    let folder = app.path().app_config_dir().ok()?;
    Some(folder.join(FILE))
}

/// `None` if nothing was saved yet.
fn read(path: &Path) -> io::Result<Option<PhysicalPosition<i32>>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(serde_json::from_str::<SavedPlace>(&text)?.icon)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn write(path: &Path, icon: PhysicalPosition<i32>) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, serde_json::to_string(&SavedPlace { icon })?)
}

#[cfg(test)]
mod tests {
    use std::{env, process};

    use super::*;

    #[test]
    fn remembers_the_place_and_survives_a_broken_file() {
        let folder = env::temp_dir().join(format!("niyeay-test-{}", process::id()));
        let path = folder.join("new folder").join(FILE);
        assert_eq!(read(&path).unwrap(), None);

        let place = PhysicalPosition::new(-250, 40);
        write(&path, place).unwrap();
        assert_eq!(read(&path).unwrap(), Some(place));

        fs::write(&path, "{\"icon\":").unwrap();
        assert!(read(&path).is_err());
        fs::remove_dir_all(&folder).unwrap();
    }
}
