//! Remembers which suggestions the user picks, if they want that.

use tauri::{AppHandle, Manager};

use crate::{suggestions::Suggestions, user_data};

/// The user picked `text` for `typed` although something else came first.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn remember_pick(typed: &str, text: &str, app: AppHandle) -> Result<(), String> {
    let is_saved = user_data::with(&app, |store| {
        let is_on = store.settings()?.remember_picks;
        if is_on {
            store.remember_pick(typed, text)?;
        }
        Ok(is_on)
    })?;
    if is_saved {
        use_in_suggestions(&app);
    }
    Ok(())
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn forget_picks(app: AppHandle) -> Result<(), String> {
    user_data::with(&app, |store| store.forget_picks())?;
    use_in_suggestions(&app);
    Ok(())
}

/// Gives the picks to the engine, or none if the user does not want that. Waits
/// while the dictionary loads.
pub fn use_in_suggestions(app: &AppHandle) {
    let result = app.state::<Suggestions>().refresh_picks(|| {
        user_data::with(app, |store| {
            if store.settings()?.remember_picks {
                store.picks()
            } else {
                Ok(Vec::new())
            }
        })
    });
    if let Err(error) = result {
        eprintln!("The picked words could not be used: {error}");
    }
}
