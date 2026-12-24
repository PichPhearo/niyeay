//! The texts on the page "About".

use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Licenses {
    /// The license of Niyeay itself.
    niyeay: &'static str,
    /// The licenses of what Niyeay contains from others, in Markdown.
    third_party: &'static str,
    /// The licenses of the code libraries, in the same form.
    libraries: &'static str,
}

/// They are part of the program, because they must come with every copy.
#[tauri::command]
pub fn licenses() -> Licenses {
    Licenses {
        niyeay: include_str!("../../../../LICENSE"),
        third_party: include_str!("../../../../THIRD_PARTY_NOTICES.md"),
        libraries: include_str!("../../../../THIRD_PARTY_LIBRARIES.md"),
    }
}
