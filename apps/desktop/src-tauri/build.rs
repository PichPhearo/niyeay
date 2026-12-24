fn main() {
    // The icons are part of the program. Without this, a changed icon is not noticed.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build();
}
