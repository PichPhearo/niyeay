//! Installs voice typing when the user asks for it, and removes it again.
//!
//! Everything is in one folder of the user. A file in it is written last, so a
//! folder that is not complete is never used.

use std::{
    fmt,
    fs::{self, File},
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

use super::{
    download::{Downloader, Listener},
    parts::{PARTS, Part, SERVICE, Use},
    service::{Place, Source},
};

const DOWNLOADS: &str = "downloads";
const RUNTIME: &str = "runtime";
const MODEL: &str = "model";
pub const LIBRARIES: &str = "libraries";
pub const SERVICE_FOLDER: &str = "service";
/// The program inside the folder for Python.
const PYTHON: &str = if cfg!(target_os = "macos") {
    "python/bin/python3.13"
} else {
    "python.exe"
};
/// Says which parts are installed, and how many bytes they need.
const COMPLETE: &str = "complete.txt";
/// The only folders that Python for Windows looks into. Without this file, it would mix
/// in parts of another Python on the computer.
const PYTHON_PATHS: (&str, &str) = ("python313._pth", "python313.zip\n.\nlibraries\nservice\n");

/// Why the installation stopped, in words for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallError {
    Cancelled,
    Connection,
    Server(u16),
    WrongFile,
    DiskFull,
    Disk(String),
    /// Windows lacks a library that comes with many programs, but not with
    /// Windows itself.
    #[cfg(not(target_os = "macos"))]
    LibraryMissing,
    /// The library for the model does not work with this macOS.
    #[cfg(target_os = "macos")]
    OldMac,
}

impl fmt::Display for InstallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => write!(f, "The download was stopped."),
            Self::Connection => write!(
                f,
                "The connection was lost. Check the internet and try again. The download goes on where it stopped."
            ),
            Self::Server(status) => write!(
                f,
                "The server did not send a file (error {status}). Try again later."
            ),
            Self::WrongFile => write!(
                f,
                "A downloaded file was damaged and has been deleted. Please try again."
            ),
            Self::DiskFull => write!(f, "There is not enough free space on the disk."),
            Self::Disk(error) => write!(f, "The files could not be saved: {error}"),
            #[cfg(not(target_os = "macos"))]
            Self::LibraryMissing => write!(
                f,
                "Voice typing needs the Visual C++ Redistributable from Microsoft. Install it from https://aka.ms/vs/17/release/vc_redist.x64.exe and try again."
            ),
            #[cfg(target_os = "macos")]
            Self::OldMac => write!(f, "Voice typing needs macOS 14 or newer."),
        }
    }
}

impl From<io::Error> for InstallError {
    fn from(error: io::Error) -> Self {
        if error.kind() == ErrorKind::StorageFull {
            Self::DiskFull
        } else {
            Self::Disk(error.to_string())
        }
    }
}

/// Whether there are parts for this kind of computer.
pub const fn is_possible() -> bool {
    cfg!(any(
        all(windows, target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64")
    ))
}

pub fn download_size() -> u64 {
    PARTS.iter().map(|part| part.size).sum()
}

/// Checked before the download, because the user has to do something first.
#[cfg(target_os = "macos")]
pub fn check_system() -> Result<(), InstallError> {
    use objc2_foundation::{NSOperatingSystemVersion, NSProcessInfo};

    let oldest = NSOperatingSystemVersion {
        majorVersion: 14,
        minorVersion: 0,
        patchVersion: 0,
    };
    if NSProcessInfo::processInfo().isOperatingSystemAtLeastVersion(oldest) {
        Ok(())
    } else {
        Err(InstallError::OldMac)
    }
}

/// Checked before the download, because the user has to do something first.
#[cfg(not(target_os = "macos"))]
pub fn check_system() -> Result<(), InstallError> {
    let windows = std::env::var_os("SystemRoot").map_or_else(|| "C:/Windows".into(), PathBuf::from);
    let is_there = |name| windows.join("System32").join(name).is_file();
    if ["msvcp140.dll", "msvcp140_1.dll"].into_iter().all(is_there) {
        Ok(())
    } else {
        Err(InstallError::LibraryMissing)
    }
}

/// Downloads and unpacks everything into `folder`. `on_unpack` is called when
/// the download is done.
pub fn install(
    folder: &Path,
    listener: &mut impl Listener,
    on_unpack: impl FnOnce(),
) -> Result<(), InstallError> {
    let result = install_parts(folder, &PARTS, &Downloader::new(), listener, on_unpack);
    if result == Err(InstallError::DiskFull) {
        // Do not leave the disk of the user full.
        let _ = remove_folder(&folder.join(DOWNLOADS));
    }
    result
}

fn install_parts(
    folder: &Path,
    parts: &[Part],
    downloader: &Downloader,
    listener: &mut impl Listener,
    on_unpack: impl FnOnce(),
) -> Result<(), InstallError> {
    let downloads = folder.join(DOWNLOADS);
    fs::create_dir_all(&downloads)?;
    let mut files = Vec::new();
    for part in parts {
        files.push((part, downloader.get(part, &downloads, listener)?));
    }
    on_unpack();
    unpack(folder, &files)?;
    // They were only needed for this.
    let _ = remove_folder(&downloads);
    Ok(())
}

fn unpack(folder: &Path, files: &[(&Part, PathBuf)]) -> Result<(), InstallError> {
    let (runtime, model) = (folder.join(RUNTIME), folder.join(MODEL));
    // First, so that a half-finished folder does not count as installed.
    remove_file(&folder.join(COMPLETE))?;
    remove_folder(&runtime)?;
    remove_folder(&model)?;
    fs::create_dir_all(&model)?;
    for (part, file) in files {
        match part.use_as {
            Use::Python => unpack_python(file, &runtime)?,
            Use::Library => unzip(file, &runtime.join(LIBRARIES))?,
            Use::Model(name) => fs::rename(file, model.join(name))?,
        }
    }
    if cfg!(windows) {
        fs::write(runtime.join(PYTHON_PATHS.0), PYTHON_PATHS.1)?;
    }
    write_service(&runtime)?;
    let parts: Vec<&Part> = files.iter().map(|(part, _)| *part).collect();
    let size = size_of(&runtime)? + size_of(&model)?;
    fs::write(folder.join(COMPLETE), format!("{size}\n{}", names(&parts)))?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn unpack_python(file: &Path, folder: &Path) -> Result<(), InstallError> {
    unzip(file, folder)
}

/// Keeps which files are programs. Like [`unzip`], this never writes outside of
/// `folder`.
#[cfg(target_os = "macos")]
fn unpack_python(file: &Path, folder: &Path) -> Result<(), InstallError> {
    let file = io::BufReader::new(File::open(file)?);
    tar::Archive::new(flate2::bufread::GzDecoder::new(file)).unpack(folder)?;
    Ok(())
}

/// Never writes outside of `folder`, whatever the names in the file are.
fn unzip(file: &Path, folder: &Path) -> Result<(), InstallError> {
    let describe = |error: zip::result::ZipError| match error {
        zip::result::ZipError::Io(error) => InstallError::from(error),
        other => InstallError::Disk(other.to_string()),
    };
    let mut archive = zip::ZipArchive::new(File::open(file)?).map_err(describe)?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(describe)?;
        let name = entry.enclosed_name().ok_or(InstallError::WrongFile)?;
        let path = folder.join(name);
        if entry.is_dir() {
            fs::create_dir_all(&path)?;
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        io::copy(&mut entry, &mut File::create(&path)?)?;
    }
    Ok(())
}

/// Writes the service of this version of Niyeay, if another one is there.
pub fn write_service(runtime: &Path) -> io::Result<()> {
    let folder = runtime.join(SERVICE_FOLDER).join("niyeay_voice");
    fs::create_dir_all(&folder)?;
    for (name, source) in SERVICE {
        let path = folder.join(name);
        if fs::read(&path).ok().as_deref() != Some(source.as_bytes()) {
            fs::write(path, source)?;
        }
    }
    Ok(())
}

/// The installed voice service, if all parts of this version are there.
pub fn installed(folder: &Path) -> Option<Place> {
    let parts: Vec<&Part> = PARTS.iter().collect();
    installed_parts(folder, &parts)?;
    let runtime = folder.join(RUNTIME);
    Some(Place {
        python: runtime.join(PYTHON),
        source: Source::Installed(runtime),
        model: folder.join(MODEL),
    })
}

/// How many bytes the installed parts need.
pub fn installed_size(folder: &Path) -> Option<u64> {
    let parts: Vec<&Part> = PARTS.iter().collect();
    installed_parts(folder, &parts)
}

fn installed_parts(folder: &Path, parts: &[&Part]) -> Option<u64> {
    let text = fs::read_to_string(folder.join(COMPLETE)).ok()?;
    let (size, installed) = text.split_once('\n')?;
    (installed == names(parts)).then(|| size.parse().ok())?
}

fn names(parts: &[&Part]) -> String {
    let names: Vec<&str> = parts.iter().map(|part| part.sha256).collect();
    names.join("\n")
}

/// Deletes everything that was installed or downloaded.
pub fn remove(folder: &Path) -> Result<(), InstallError> {
    remove_file(&folder.join(COMPLETE))?;
    for name in [RUNTIME, MODEL, DOWNLOADS] {
        remove_folder(&folder.join(name))?;
    }
    // Only if nothing else is in it.
    let _ = fs::remove_dir(folder);
    Ok(())
}

fn remove_folder(folder: &Path) -> io::Result<()> {
    ignore_missing(fs::remove_dir_all(folder))
}

fn remove_file(file: &Path) -> io::Result<()> {
    ignore_missing(fs::remove_file(file))
}

fn ignore_missing(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// How many bytes the files in `folder` need.
pub fn size_of(folder: &Path) -> io::Result<u64> {
    let mut size = 0;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let data = entry.metadata()?;
        size += if data.is_dir() {
            size_of(&entry.path())?
        } else {
            data.len()
        };
    }
    Ok(size)
}

#[cfg(test)]
mod tests {
    use std::{env, io::Write, process};

    use zip::write::SimpleFileOptions;

    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let folder = env::temp_dir().join(format!("niyeay-install-{name}-{}", process::id()));
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }

        fn zip(&self, name: &str, entry: &str, text: &str) -> PathBuf {
            let path = self.0.join(name);
            let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
            zip.start_file(entry, SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
            zip.finish().unwrap();
            path
        }

        #[cfg(not(target_os = "macos"))]
        fn python(&self, name: &str, text: &str) -> PathBuf {
            self.zip(name, PYTHON, text)
        }

        #[cfg(target_os = "macos")]
        fn python(&self, name: &str, text: &str) -> PathBuf {
            let path = self.0.join(name);
            let file = File::create(&path).unwrap();
            let file = flate2::write::GzEncoder::new(file, flate2::Compression::fast());
            let mut tar = tar::Builder::new(file);
            let mut header = tar::Header::new_gnu();
            header.set_size(text.len() as u64);
            header.set_mode(0o755);
            tar.append_data(&mut header, PYTHON, text.as_bytes())
                .unwrap();
            tar.into_inner().unwrap().finish().unwrap();
            path
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const fn part(sha256: &'static str, use_as: Use) -> Part {
        Part {
            address: "",
            size: 0,
            sha256,
            use_as,
        }
    }

    #[test]
    fn unpacks_marks_as_complete_and_removes() {
        let test = Folder::new("all");
        let parts = [
            part("a", Use::Python),
            part("b", Use::Library),
            part("c", Use::Model("config.json")),
        ];
        let config = test.0.join("c");
        fs::write(&config, "{}").unwrap();
        let files = [
            (&parts[0], test.python("a", "py")),
            (&parts[1], test.zip("b", "numpy/core.py", "np")),
            (&parts[2], config),
        ];
        let folder = test.0.join("voice");
        // Left over from an older version.
        fs::create_dir_all(folder.join("runtime/libraries/old")).unwrap();
        unpack(&folder, &files).unwrap();

        let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap();
        assert_eq!(read(&format!("runtime/{PYTHON}")), "py");
        assert_eq!(read("runtime/libraries/numpy/core.py"), "np");
        assert_eq!(read("model/config.json"), "{}");
        #[cfg(windows)]
        assert_eq!(read("runtime/python313._pth"), PYTHON_PATHS.1);
        assert!(!folder.join("runtime/libraries/old").exists());
        assert!(read("runtime/service/niyeay_voice/__main__.py").contains("def main"));

        let all: Vec<&Part> = parts.iter().collect();
        assert!(installed_parts(&folder, &all).unwrap() > 6);
        // Another version of Niyeay needs other parts.
        assert_eq!(installed_parts(&folder, &all[..2]), None);
        assert!(installed(&folder).is_none());

        fs::write(folder.join("notes.txt"), "mine").unwrap();
        remove(&folder).unwrap();
        remove(&folder).unwrap();
        assert_eq!(installed_parts(&folder, &all), None);
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    }

    /// Downloads more than 400 MB into the folder `NIYEAY_VOICE_INSTALLED`.
    #[test]
    #[ignore = "downloads everything into NIYEAY_VOICE_INSTALLED"]
    fn installs_the_real_parts() {
        struct Silent;
        impl Listener for Silent {
            fn on_bytes(&mut self, _bytes: u64) {}
            fn is_cancelled(&self) -> bool {
                false
            }
        }
        let folder = PathBuf::from(env::var("NIYEAY_VOICE_INSTALLED").unwrap());
        check_system().unwrap();
        install(&folder, &mut Silent, || {}).unwrap();
        assert!(installed(&folder).unwrap().python.is_file());
        println!("{} bytes", installed_size(&folder).unwrap());
    }

    #[test]
    fn a_new_version_of_the_service_replaces_the_old_one() {
        let test = Folder::new("service");
        let main = test.0.join("service/niyeay_voice/__main__.py");
        write_service(&test.0).unwrap();
        let new = fs::read(&main).unwrap();
        fs::write(&main, "old").unwrap();
        write_service(&test.0).unwrap();
        assert_eq!(fs::read(&main).unwrap(), new);
    }

    #[test]
    fn a_zip_file_cannot_write_outside_its_folder() {
        let test = Folder::new("outside");
        let file = test.zip("bad", "../outside.txt", "x");
        let folder = test.0.join("inside");
        assert_eq!(unzip(&file, &folder), Err(InstallError::WrongFile));
        assert!(!test.0.join("outside.txt").exists());
    }
}
