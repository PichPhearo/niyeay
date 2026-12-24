//! Downloads one file and makes sure that it is the right one.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use sha2::{Digest, Sha256};
use ureq::{
    Agent,
    http::{StatusCode, header},
    tls::{RootCerts, TlsConfig, TlsProvider},
};

use super::{install::InstallError, parts::Part};

const CONNECT_TIME: Duration = Duration::from_secs(20);
/// A connection that sends nothing for this long is given up.
const SILENCE: Duration = Duration::from_secs(30);
/// Tries in a row without a single new byte.
const MAX_TRIES: u32 = 3;
const PAUSE: Duration = Duration::from_secs(2);
const BLOCK: usize = 128 * 1024;

/// Hears about new bytes, and answers whether to go on.
pub trait Listener {
    fn on_bytes(&mut self, bytes: u64);
    fn is_cancelled(&self) -> bool;
}

pub struct Downloader {
    agent: Agent,
    pause: Duration,
}

impl Downloader {
    pub fn new() -> Self {
        Self::with(true, PAUSE)
    }

    fn with(https_only: bool, pause: Duration) -> Self {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            // The certificates of Windows, so it also works in company networks.
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .tls_config(tls)
            .https_only(https_only)
            .http_status_as_error(false)
            .timeout_resolve(Some(CONNECT_TIME))
            .timeout_connect(Some(CONNECT_TIME))
            .timeout_recv_response(Some(SILENCE))
            .timeout_per_read(Some(SILENCE))
            .build();
        Self {
            agent: config.into(),
            pause,
        }
    }

    /// Returns the complete, checked file in `folder`. Goes on where an earlier
    /// download stopped.
    pub fn get(
        &self,
        part: &Part,
        folder: &Path,
        listener: &mut impl Listener,
    ) -> Result<PathBuf, InstallError> {
        let finished = folder.join(part.sha256);
        if fs::metadata(&finished).is_ok_and(|file| file.len() == part.size) {
            listener.on_bytes(part.size);
            return Ok(finished);
        }
        let path = folder.join(format!("{}.part", part.sha256));
        let mut unfinished = Unfinished::open(&path, part.size)?;
        listener.on_bytes(unfinished.length);

        let mut tries = 0;
        while unfinished.length < part.size {
            let before = unfinished.length;
            let result = self.receive(part, &mut unfinished, listener);
            if listener.is_cancelled() {
                return Err(InstallError::Cancelled);
            }
            tries = if unfinished.length > before {
                0
            } else {
                tries + 1
            };
            match result {
                Err(InstallError::Connection) if tries < MAX_TRIES => thread::sleep(self.pause),
                Err(error) => return Err(error),
                Ok(()) => {}
            }
        }
        let is_right = unfinished.sha256() == part.sha256;
        if !is_right {
            // Going on with it would never work.
            let _ = fs::remove_file(&path);
            return Err(InstallError::WrongFile);
        }
        fs::rename(&path, &finished)?;
        Ok(finished)
    }

    /// One connection. Fails with `Connection` when it ends too early.
    fn receive(
        &self,
        part: &Part,
        unfinished: &mut Unfinished,
        listener: &mut impl Listener,
    ) -> Result<(), InstallError> {
        let start = unfinished.length;
        let mut request = self.agent.get(part.address);
        if start > 0 {
            request = request.header(header::RANGE, format!("bytes={start}-"));
        }
        let response = request.call().map_err(|_| InstallError::Connection)?;
        let status = response.status();
        let is_rest = status == StatusCode::PARTIAL_CONTENT
            && response
                .headers()
                .get(header::CONTENT_RANGE)
                .and_then(|range| range.to_str().ok())
                .is_some_and(|range| range.starts_with(&format!("bytes {start}-")));
        if start > 0 && !is_rest {
            // This server cannot go on in the middle of a file, or has another.
            return Err(InstallError::Server(status.as_u16()));
        }
        if start == 0 && status != StatusCode::OK {
            // Busy servers recover, so these are tried again.
            return Err(if status.is_server_error() {
                InstallError::Connection
            } else {
                InstallError::Server(status.as_u16())
            });
        }

        let mut body = response.into_body().into_reader();
        let mut block = vec![0; BLOCK];
        while unfinished.length < part.size {
            if listener.is_cancelled() {
                return Err(InstallError::Cancelled);
            }
            let wanted = usize::try_from(part.size - unfinished.length).unwrap_or(BLOCK);
            let wanted = wanted.min(BLOCK);
            let count = body
                .read(&mut block[..wanted])
                .map_err(|_| InstallError::Connection)?;
            if count == 0 {
                return Err(InstallError::Connection);
            }
            unfinished.add(&block[..count])?;
            listener.on_bytes(count as u64);
        }
        Ok(())
    }
}

/// A file that is still being written, with the checksum of what is there.
struct Unfinished {
    file: File,
    length: u64,
    hash: Sha256,
}

impl Unfinished {
    fn open(path: &Path, size: u64) -> io::Result<Self> {
        if fs::metadata(path).is_ok_and(|file| file.len() > size) {
            fs::remove_file(path)?;
        }
        let mut hash = Sha256::new();
        let mut length = 0;
        if let Ok(mut old) = File::open(path) {
            let mut block = vec![0; BLOCK];
            loop {
                let count = old.read(&mut block)?;
                if count == 0 {
                    break;
                }
                hash.update(&block[..count]);
                length += count as u64;
            }
        }
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        Ok(Self { file, length, hash })
    }

    fn add(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.file.write_all(bytes)?;
        self.hash.update(bytes);
        self.length += bytes.len() as u64;
        Ok(())
    }

    fn sha256(self) -> String {
        hex(&self.hash.finalize())
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

#[cfg(test)]
mod tests {
    use std::{
        env,
        io::{BufRead, BufReader},
        net::TcpListener,
        process,
        sync::{Arc, Mutex},
    };

    use super::super::parts::Use;
    use super::*;

    /// What the server does with one connection.
    #[derive(Clone, Copy)]
    enum Reply {
        /// Sends what was asked for.
        Normal,
        /// Stops after this many bytes.
        Stop(usize),
        /// Ignores that only the rest was asked for.
        Whole,
        Status(u16),
    }

    /// A server on this computer. Returns its address and the ranges that were
    /// asked for.
    fn serve(data: Vec<u8>, replies: Vec<Reply>) -> (String, Arc<Mutex<Vec<String>>>) {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/file", server.local_addr().unwrap());
        let ranges = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&ranges);
        thread::spawn(move || {
            for reply in replies {
                let (mut connection, _) = server.accept().unwrap();
                let mut range = String::new();
                for line in BufReader::new(connection.try_clone().unwrap()).lines() {
                    let line = line.unwrap().to_lowercase();
                    if line.is_empty() {
                        break;
                    }
                    if let Some(value) = line.strip_prefix("range: ") {
                        value.clone_into(&mut range);
                    }
                }
                let start = range
                    .strip_prefix("bytes=")
                    .and_then(|r| r.strip_suffix('-'))
                    .and_then(|start| start.parse::<usize>().ok());
                seen.lock().unwrap().push(range);
                let (status, from) = match (reply, start) {
                    (Reply::Status(status), _) => (status, data.len()),
                    (Reply::Whole, _) | (_, None) => (200, 0),
                    (_, Some(start)) => (206, start),
                };
                let rest = &data[from..];
                let head = format!(
                    "HTTP/1.1 {status} x\r\nContent-Length: {}\r\nContent-Range: bytes {from}-{}/{}\r\nConnection: close\r\n\r\n",
                    rest.len(),
                    data.len().saturating_sub(1),
                    data.len()
                );
                let end = match reply {
                    Reply::Stop(count) => count.min(rest.len()),
                    _ => rest.len(),
                };
                let _ = connection.write_all(head.as_bytes());
                let _ = connection.write_all(&rest[..end]);
            }
        });
        (address, ranges)
    }

    #[derive(Default)]
    struct Count {
        bytes: u64,
        /// Cancels after this many bytes.
        limit: Option<u64>,
    }

    impl Listener for Count {
        fn on_bytes(&mut self, bytes: u64) {
            self.bytes += bytes;
        }

        fn is_cancelled(&self) -> bool {
            self.limit.is_some_and(|limit| self.bytes >= limit)
        }
    }

    struct Case {
        part: Part,
        folder: PathBuf,
        ranges: Arc<Mutex<Vec<String>>>,
    }

    impl Case {
        fn new(name: &str, data: &[u8], replies: Vec<Reply>) -> Self {
            let folder = env::temp_dir().join(format!("niyeay-get-{name}-{}", process::id()));
            fs::create_dir_all(&folder).unwrap();
            let (address, ranges) = serve(data.to_vec(), replies);
            let part = Part {
                address: address.leak(),
                size: data.len() as u64,
                sha256: hex(&Sha256::digest(data)).leak(),
                use_as: Use::Library,
            };
            Self {
                part,
                folder,
                ranges,
            }
        }

        fn get(&self, listener: &mut Count) -> Result<Vec<u8>, InstallError> {
            let downloader = Downloader::with(false, Duration::ZERO);
            let path = downloader.get(&self.part, &self.folder, listener)?;
            Ok(fs::read(path).unwrap())
        }
    }

    impl Drop for Case {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    fn data() -> Vec<u8> {
        (0..700_000_u32).flat_map(u32::to_le_bytes).collect()
    }

    #[test]
    fn goes_on_after_a_lost_connection() {
        let data = data();
        let case = Case::new("lost", &data, vec![Reply::Stop(1_000_000), Reply::Normal]);
        let mut count = Count::default();
        assert_eq!(case.get(&mut count).unwrap(), data);
        assert_eq!(count.bytes, data.len() as u64);
        let ranges = case.ranges.lock().unwrap();
        assert_eq!(ranges[0], "");
        assert_ne!(ranges[1], "");
        drop(ranges);
        // It is there now, so nothing is asked for again.
        assert_eq!(case.get(&mut Count::default()).unwrap(), data);
    }

    #[test]
    fn goes_on_after_the_user_cancelled() {
        let data = data();
        let case = Case::new("cancel", &data, vec![Reply::Normal, Reply::Normal]);
        let mut count = Count {
            limit: Some(500_000),
            ..Count::default()
        };
        assert_eq!(case.get(&mut count), Err(InstallError::Cancelled));
        let mut count = Count::default();
        assert_eq!(case.get(&mut count).unwrap(), data);
        assert_eq!(count.bytes, data.len() as u64);
        let range = case.ranges.lock().unwrap()[1].clone();
        let start: u64 = range["bytes=".len()..range.len() - 1].parse().unwrap();
        assert!(start >= 500_000, "{range}");
    }

    #[test]
    fn never_keeps_a_wrong_file() {
        let data = data();
        let mut case = Case::new("wrong", &data, vec![Reply::Normal]);
        case.part.sha256 = "00";
        assert_eq!(
            case.get(&mut Count::default()),
            Err(InstallError::WrongFile)
        );
        assert_eq!(fs::read_dir(&case.folder).unwrap().count(), 0);
    }

    #[test]
    fn gives_up_when_nothing_comes() {
        let case = Case::new("none", &data(), vec![Reply::Stop(0); 9]);
        assert_eq!(
            case.get(&mut Count::default()),
            Err(InstallError::Connection)
        );
        assert_eq!(case.ranges.lock().unwrap().len(), MAX_TRIES as usize);
        let case = Case::new("gone", &data(), vec![Reply::Status(404)]);
        assert_eq!(
            case.get(&mut Count::default()),
            Err(InstallError::Server(404))
        );
    }

    #[test]
    fn does_not_mix_two_answers() {
        let case = Case::new("mix", &data(), vec![Reply::Stop(300_000), Reply::Whole]);
        assert_eq!(
            case.get(&mut Count::default()),
            Err(InstallError::Server(200))
        );
    }

    #[test]
    fn only_uses_safe_connections() {
        let case = Case::new("http", b"abc", vec![Reply::Normal; 9]);
        let result = Downloader::with(true, Duration::ZERO).get(
            &case.part,
            &case.folder,
            &mut Count::default(),
        );
        assert_eq!(result, Err(InstallError::Connection));
        assert!(case.ranges.lock().unwrap().is_empty());
    }
}
