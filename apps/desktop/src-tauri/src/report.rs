//! Sends the report of a wrong word to the makers of Niyeay.
//!
//! It goes to the website of Niyeay, which passes it to a Telegram bot. The token
//! of the bot is only there, because everybody can read this program.

use ureq::{
    Agent,
    http::{StatusCode, header},
};

use crate::web;

/// Keep in step with `functions/api/report.ts` of the website.
const ADDRESS: &str = "https://niyeay.pichphearo.dev/api/report";
const NAME: &str = concat!("Niyeay/", env!("CARGO_PKG_VERSION"));

/// Only called by a click of the user, who sees the whole `text`.
#[tauri::command(async)]
pub fn send_report(text: &str) -> Result<(), String> {
    send(&web::agent(true), ADDRESS, text)
}

fn send(agent: &Agent, address: &str, text: &str) -> Result<(), String> {
    let response = agent
        .post(address)
        .header(header::USER_AGENT, NAME)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .send(text)
        .map_err(|_| "The report could not be sent. Check the internet and try again.")?;
    match response.status() {
        // Another good answer, such as a page, would not come from the bot.
        StatusCode::NO_CONTENT => Ok(()),
        StatusCode::TOO_MANY_REQUESTS => {
            Err("Too many reports at once. Please wait a moment and try again.".to_owned())
        }
        _ => Err("The report could not be sent. Please try again later.".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    use super::*;

    const REPORT: &str = "Typed: prek\nShould be: ព្រឹក";

    /// Sends the report to a small server. Returns the result and what arrived.
    fn send_to_server(answer: &'static str) -> (Result<(), String>, String) {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/api/report", server.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut connection, _) = server.accept().unwrap();
            let mut request = Vec::new();
            let mut block = [0; 1024];
            while !request.ends_with(REPORT.as_bytes()) {
                let length = connection.read(&mut block).unwrap();
                assert_ne!(length, 0, "the report ended too early");
                request.extend_from_slice(&block[..length]);
            }
            write!(connection, "HTTP/1.1 {answer}\r\nContent-Length: 0\r\n\r\n").unwrap();
            String::from_utf8(request).unwrap()
        });
        let result = send(&web::agent(false), &address, REPORT);
        (result, server.join().unwrap())
    }

    #[test]
    fn sends_only_the_report() {
        let (result, request) = send_to_server("204 No Content");
        assert_eq!(result, Ok(()));
        let (head, body) = request.split_once("\r\n\r\n").unwrap();
        assert_eq!(body, REPORT);
        assert!(head.starts_with("POST /api/report "), "{head}");
        // The website asks for it.
        let length = format!("content-length: {}", REPORT.len());
        assert!(head.to_lowercase().contains(&length), "{head}");
        assert!(!head.to_lowercase().contains("origin:"), "{head}");
    }

    #[test]
    fn says_when_it_did_not_arrive() {
        for answer in ["200 OK", "502 Bad Gateway"] {
            let error = send_to_server(answer).0.unwrap_err();
            assert!(error.ends_with("try again later."), "{error}");
        }
        let error = send_to_server("429 Too Many Requests").0.unwrap_err();
        assert!(error.starts_with("Too many"), "{error}");
        // Nobody listens there, and it is not a safe connection either.
        let error = send(&web::agent(true), "http://127.0.0.1:9", REPORT).unwrap_err();
        assert!(error.contains("Check the internet"), "{error}");
    }
}
