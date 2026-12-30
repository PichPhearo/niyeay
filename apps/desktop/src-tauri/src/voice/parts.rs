//! What voice typing needs besides Niyeay itself, and where it comes from.
//!
//! Every file has one exact version. Its SHA-256 value is checked before it is
//! used, so a changed file is never opened.

/// A file to download.
#[derive(Debug, Clone, Copy)]
pub struct Part {
    pub address: &'static str,
    pub size: u64,
    /// SHA-256 in small hexadecimal digits.
    pub sha256: &'static str,
    pub use_as: Use,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    /// Python itself, in a zip file for Windows and in a tar file for the Mac.
    Python,
    /// A zip file with a Python library.
    Library,
    /// A file of the model with this name.
    Model(&'static str),
}

macro_rules! model {
    ($name:literal, $size:literal, $sha256:literal) => {
        Part {
            address: concat!(
                "https://huggingface.co/Nukthean/krama-asr-khmer-onnx/resolve/",
                "9554f6e80d9055bb0ee19686fc6bb51f306442e4/",
                $name
            ),
            size: $size,
            sha256: $sha256,
            use_as: Use::Model($name),
        }
    };
}

/// Python and its libraries for one kind of computer.
type Runtime = [Part; 3];

const WINDOWS: Runtime = [
    // Python for programs that bring their own copy. It needs no installation
    // and does not touch another Python on the computer.
    Part {
        address: "https://www.python.org/ftp/python/3.13.11/python-3.13.11-embed-amd64.zip",
        size: 10_927_990,
        sha256: "1ec066fb61ba5e8c73e29e048cd07c26850f74585e3a116005135b31b8004890",
        use_as: Use::Python,
    },
    Part {
        address: "https://files.pythonhosted.org/packages/45/74/bb9161943fb65caf24e4bb04c788f5c7815e6cb78ac595e7f46781033c82/numpy-2.5.5-cp313-cp313-win_amd64.whl",
        size: 12_573_354,
        sha256: "e0608d1585557b68dcb6a70a41654f7536567960afad79d91752d2863b242b68",
        use_as: Use::Library,
    },
    Part {
        address: "https://files.pythonhosted.org/packages/6f/ee/a776ccc71ba54de3739c20c7c815d9695c55db1d08e2b3c621452676c23f/onnxruntime-1.32.0-cp313-cp313-win_amd64.whl",
        size: 16_697_937,
        sha256: "c7f9aa98036ba2a47aa041a4a8c6d0a1f7bfe1bde44c131dcd15ce334f2f148d",
        use_as: Use::Library,
    },
];

/// For Macs with an Apple chip and macOS 14 or newer.
const MAC: Runtime = [
    // The makers of Python have no version for this. This one is also used by `uv`.
    Part {
        address: "https://github.com/astral-sh/python-build-standalone/releases/download/20261215/cpython-3.13.18%2B20261215-aarch64-apple-darwin-install_only_stripped.tar.gz",
        size: 22_986_874,
        sha256: "d48c41b0e03bb060c3a87e18b00e4b1947671fb0286fa6c9066e1637f40c82c8",
        use_as: Use::Python,
    },
    Part {
        address: "https://files.pythonhosted.org/packages/03/bd/a1a721ab8da5632c811caf56b7735646a440eddbbf6e57817ae1a900c9c9/numpy-2.5.5-cp313-cp313-macosx_14_0_arm64.whl",
        size: 5_508_218,
        sha256: "e0cf407a83118faf0463ade48a4533982f1737c7c58aac29e08855f7d9ad2977",
        use_as: Use::Library,
    },
    Part {
        address: "https://files.pythonhosted.org/packages/f1/0c/97eb4ac42266545d7630e8231f8cc969f5c3f144d2ee6cb568ef45f81360/onnxruntime-1.32.0-cp313-cp313-macosx_14_0_arm64.whl",
        size: 22_518_865,
        sha256: "27bf5dad46355a8a435c9c4e1556464d99ca834ea44e0f452909712068b8821b",
        use_as: Use::Library,
    },
];

const RUNTIME: Runtime = if cfg!(target_os = "macos") {
    MAC
} else {
    WINDOWS
};

/// The model must be the one in `model_files.py`, and the libraries those in
/// `uv.lock`. Tests compare them.
pub const PARTS: [Part; 8] = [
    RUNTIME[0],
    RUNTIME[1],
    RUNTIME[2],
    model!(
        "config.json",
        1_233,
        "99a51a11b26b1f7776fecef1c5da07e8ef23ded16b0740ad96de09f6671b0568"
    ),
    model!(
        "vocab.json",
        86_951,
        "57f66045dd13336adaf64c6d6ca5015700e571ac4106ba3b1c6442fd16624a71"
    ),
    model!(
        "logmel_params.npz",
        133_384,
        "1451d9bd2fb54b0d9e09e1c28a1b1f1835c36bc057a595c1acb8022066f0fd95"
    ),
    model!(
        "decoder.int8.onnx",
        27_637_990,
        "75e23b003b41cf666d59851e8633a4e10618bda29868ea62401489b6ce259357"
    ),
    model!(
        "encoder.int8.onnx",
        355_974_015,
        "9f7e20cb46c9a5a379be1b16a29670fa6525be156f317ab6abbe42df815c418e"
    ),
];

macro_rules! source {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!(
                "../../../../../services/voice/src/niyeay_voice/",
                $name
            )),
        )
    };
}

/// The voice service itself. It is part of Niyeay, so that both always fit
/// together.
pub const SERVICE: [(&str, &str); 12] = [
    source!("__init__.py"),
    source!("__main__.py"),
    source!("audio.py"),
    source!("decoding.py"),
    source!("features.py"),
    source!("full_speed.py"),
    source!("known_words.py"),
    source!("model.py"),
    source!("model_files.py"),
    source!("protocol.py"),
    source!("service.py"),
    source!("transcriber.py"),
];

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use super::*;

    #[test]
    fn the_parts_are_the_tested_ones() {
        let model_files =
            include_str!("../../../../../services/voice/src/niyeay_voice/model_files.py");
        let libraries = include_str!("../../../../../services/voice/uv.lock");
        for part in PARTS.into_iter().chain(WINDOWS).chain(MAC) {
            match part.use_as {
                Use::Model(name) => {
                    assert!(model_files.contains(&format!("\"{name}\"")), "{name}");
                    assert!(model_files.contains(part.sha256), "{name}");
                    let revision = part.address.split('/').nth_back(1).unwrap();
                    assert!(model_files.contains(revision), "{name}");
                }
                Use::Library => {
                    let entry = libraries
                        .lines()
                        .find(|line| line.contains(part.address))
                        .expect("the library is in uv.lock");
                    assert!(entry.contains(part.sha256));
                    assert!(entry.contains(&format!("size = {}", part.size)));
                }
                Use::Python => {}
            }
        }
        let models = PARTS.iter().filter(|p| matches!(p.use_as, Use::Model(_)));
        assert_eq!(models.count(), model_files.matches("ModelFile(").count());
    }

    #[test]
    fn the_whole_service_is_included() {
        let folder =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../services/voice/src/niyeay_voice");
        let mut files: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .filter(|name| Path::new(name).extension().is_some_and(|e| e == "py"))
            .collect();
        files.sort();
        assert_eq!(files, SERVICE.map(|(name, _)| name));
    }
}
