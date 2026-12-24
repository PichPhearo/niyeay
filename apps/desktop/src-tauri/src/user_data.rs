//! The file with the user's settings and own words.

use std::sync::{Mutex, OnceLock, PoisonError};

use niyeay_user_data::{Error, Store};
use tauri::{AppHandle, Manager};

const FILE: &str = "niyeay.sqlite";

/// Opened when it is first needed. If that fails, Niyeay still works with its
/// usual settings, but nothing can be saved.
#[derive(Default)]
pub struct UserData(OnceLock<Result<Mutex<Store>, String>>);

/// Reads or changes the user's data. Errors are in words for the user.
pub fn with<T>(
    app: &AppHandle,
    action: impl FnOnce(&mut Store) -> Result<T, Error>,
) -> Result<T, String> {
    let data = app.state::<UserData>();
    let store = data.0.get_or_init(|| open(app).map(Mutex::new));
    let store = store.as_ref().map_err(Clone::clone)?;
    let mut store = store.lock().unwrap_or_else(PoisonError::into_inner);
    action(&mut store).map_err(|error| error.to_string())
}

fn open(app: &AppHandle) -> Result<Store, String> {
    let folder = app.path().app_data_dir();
    let folder = folder.map_err(|error| error.to_string())?;
    Store::open(&folder.join(FILE)).map_err(|error| error.to_string())
}
