//! Words that were corrected for everybody after this version was made.
//!
//! Once a day, the list is downloaded from the website of Niyeay and kept for the
//! time without internet. Nothing about the user or their words is sent.

use std::{
    fs, io,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use niyeay_dictionary::Correction;
use tauri::{AppHandle, Manager};
use ureq::{
    Agent,
    http::{StatusCode, header},
};

use crate::{preferences, suggestions::Suggestions, web};

/// Keep in step with `functions/api/words.ts` of the website.
const ADDRESS: &str = "https://niyeay.pichphearo.dev/api/words";
const FILE: &str = "corrections.tsv";
/// Room for many thousands of words. A larger answer is something else.
const MAX_BYTES: u64 = 512 * 1024;
/// Niyeay should be ready for typing first.
const FIRST_DOWNLOAD: Duration = Duration::from_secs(30);
const DOWNLOAD_EVERY: Duration = Duration::from_hours(24);
/// How often to see whether a download is due. Also the pause after a failed one.
const PAUSE: Duration = Duration::from_hours(1);

/// Downloads the list once a day, as long as the user allows it.
pub fn keep_current(app: AppHandle) {
    thread::spawn(move || {
        let mut last: Option<Instant> = None;
        thread::sleep(FIRST_DOWNLOAD);
        loop {
            let is_due = last.is_none_or(|last| last.elapsed() >= DOWNLOAD_EVERY);
            if is_due && preferences::uses_corrections(&app) && update(&app) {
                last = Some(Instant::now());
            }
            thread::sleep(PAUSE);
        }
    });
}

/// Uses the saved list or none after the user changed the setting, and looks for a
/// newer one.
pub fn on_setting_changed(app: &AppHandle) {
    use_in_suggestions(app);
    if preferences::uses_corrections(app) {
        let app = app.clone();
        thread::spawn(move || update(&app));
    }
}

/// Gives the saved words to the engine, or none if the user does not want them.
/// Waits while the dictionary loads.
pub fn use_in_suggestions(app: &AppHandle) {
    let result = app.state::<Suggestions>().refresh_corrections(|| {
        if preferences::uses_corrections(app) {
            Ok(saved(&file(app)?))
        } else {
            Ok(Vec::new())
        }
    });
    if let Err(error) = result {
        eprintln!("The corrected words could not be used: {error}");
    }
}

/// Returns false if there should be a new try soon. Often there is just no internet,
/// so the user is not bothered.
fn update(app: &AppHandle) -> bool {
    let result = download(&web::agent(true), ADDRESS)
        .and_then(|list| save(&file(app)?, &list).map_err(|error| error.to_string()));
    match result {
        Ok(is_new) => {
            if is_new {
                use_in_suggestions(app);
            }
            true
        }
        Err(error) => {
            eprintln!("No new corrected words: {error}");
            false
        }
    }
}

fn file(app: &AppHandle) -> Result<PathBuf, String> {
    let folder = app.path().app_data_dir();
    Ok(folder.map_err(|error| error.to_string())?.join(FILE))
}

/// The words of a list that was downloaded before, if there is one.
fn saved(file: &Path) -> Vec<Correction> {
    let list = fs::read_to_string(file).ok();
    list.and_then(|list| Correction::read_list(&list))
        .unwrap_or_default()
}

/// Returns whether the list is another one than before.
fn save(file: &Path, list: &str) -> io::Result<bool> {
    if fs::read_to_string(file).is_ok_and(|known| known == list) {
        return Ok(false);
    }
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    // A crash while writing leaves the old list.
    let unfinished = file.with_extension("new");
    fs::write(&unfinished, list)?;
    fs::rename(&unfinished, file)?;
    Ok(true)
}

fn download(agent: &Agent, address: &str) -> Result<String, String> {
    let mut response = agent
        .get(address)
        .header(header::USER_AGENT, web::NAME)
        .call()
        .map_err(|error| error.to_string())?;
    if response.status() != StatusCode::OK {
        return Err(format!("the website answered {}", response.status()));
    }
    let body = response.body_mut().with_config().limit(MAX_BYTES);
    let list = body.read_to_string().map_err(|error| error.to_string())?;
    // A hotel, for example, answers with its own page before one signs in.
    match Correction::read_list(&list) {
        Some(_) => Ok(list),
        None => Err("the answer is not a list of words".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use std::{
        env,
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        process,
    };

    use super::*;

    const LIST: &str = "# Niyeay corrections 1\nprek\tព្រឹក\n";

    /// Downloads from a small server. Returns the result and what was asked.
    fn download_from_server(
        status: &'static str,
        body: String,
    ) -> (Result<String, String>, String) {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/api/words", server.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut connection, _) = server.accept().unwrap();
            let lines = BufReader::new(connection.try_clone().unwrap()).lines();
            let request: Vec<String> = lines
                .map(Result::unwrap)
                .take_while(|line| !line.is_empty())
                .collect();
            let length = body.len();
            // Niyeay may hang up when an answer is too long.
            let _ = write!(
                connection,
                "HTTP/1.1 {status}\r\nContent-Length: {length}\r\n\r\n{body}"
            );
            request.join("\n")
        });
        let result = download(&web::agent(false), &address);
        (result, server.join().unwrap())
    }

    #[test]
    fn downloads_the_list_and_sends_nothing_about_the_user() {
        let (list, request) = download_from_server("200 OK", LIST.to_owned());
        assert_eq!(list.unwrap(), LIST);
        assert!(
            request.starts_with("GET /api/words HTTP/1.1\n"),
            "{request}"
        );
        for line in request.lines().skip(1) {
            let (name, _) = line.split_once(':').unwrap();
            let name = name.to_lowercase();
            let is_usual = ["host", "user-agent", "accept", "accept-encoding"];
            assert!(is_usual.contains(&name.as_str()), "{line}");
        }
    }

    #[test]
    fn refuses_everything_that_is_not_a_list() {
        let long = LIST.to_owned() + &"# more\n".repeat(80_000);
        for (status, body) in [
            ("200 OK", "<!doctype html>".to_owned()),
            ("503 Service Unavailable", LIST.to_owned()),
            ("200 OK", long),
        ] {
            assert!(download_from_server(status, body).0.is_err(), "{status}");
        }
    }

    #[test]
    fn keeps_the_last_list() {
        let folder = env::temp_dir().join(format!("niyeay-corrections-{}", process::id()));
        let file = folder.join("new folder").join(FILE);
        assert_eq!(saved(&file), []);
        assert!(save(&file, LIST).unwrap());
        assert!(!save(&file, LIST).unwrap());
        assert_eq!(saved(&file)[0].pick().text(), "ព្រឹក");
        // Everything was taken back.
        assert!(save(&file, "# Niyeay corrections 1\n").unwrap());
        assert_eq!(saved(&file), []);
        fs::remove_dir_all(&folder).unwrap();
    }
}
