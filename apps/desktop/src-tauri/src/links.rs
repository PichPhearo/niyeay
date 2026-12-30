//! The web pages that Niyeay can show in the browser of the user.
//!
//! The page only names a link. So it can never open another address, a file or a
//! program.

use serde::Deserialize;

/// Keep in step with `LinkName` in `ExternalLink.tsx`.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Link {
    VoiceModel,
    Python,
    NumPy,
    OnnxRuntime,
    /// Where new versions of Niyeay are.
    Releases,
}

impl Link {
    /// The versions are those in `voice/parts.rs`.
    const fn address(self) -> &'static str {
        match self {
            Self::VoiceModel => "https://huggingface.co/Nukthean/krama-asr-khmer-onnx",
            Self::Python if cfg!(target_os = "macos") => {
                "https://github.com/astral-sh/python-build-standalone/releases/tag/20261215"
            }
            Self::Python => "https://www.python.org/downloads/release/python-31311/",
            Self::NumPy => "https://pypi.org/project/numpy/2.5.5/",
            Self::OnnxRuntime => "https://pypi.org/project/onnxruntime/1.32.0/",
            Self::Releases => "https://github.com/PichPhearo/niyeay/releases/latest",
        }
    }
}

/// Only called by a click of the user.
#[tauri::command(async)]
pub fn open_link(link: Link) -> Result<(), String> {
    tauri_plugin_opener::open_url(link.address(), None::<&str>)
        .map_err(|error| format!("The browser could not be opened: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_can_only_name_known_links() {
        let read = |text: &str| serde_json::from_str::<Link>(text);
        for name in ["voiceModel", "python", "numPy", "onnxRuntime", "releases"] {
            let link = read(&format!("\"{name}\"")).unwrap();
            assert!(link.address().starts_with("https://"));
        }
        assert!(read("\"https://example.com\"").is_err());
    }
}
