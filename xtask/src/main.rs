//! `cargo xtask ui`: compiles the page to WebAssembly and gathers its files in `crates/ui/dist`,
//! with nothing to install besides the `wasm32-unknown-unknown` target.

use std::{env, error::Error, fs, path::Path, process::Command};

fn main() -> Result<(), Box<dyn Error>> {
    match env::args().nth(1).as_deref() {
        Some("ui") => build_ui(),
        _ => Err("usage: cargo xtask ui".into()),
    }
}

fn build_ui() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()?;
    let target = root.join("target/ui");
    let ui = root.join("crates/ui");
    let dist = ui.join("dist");

    // Its own target folder: `tauri dev` holds the lock of the main one.
    let status = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(&root)
        .args(["build", "--release", "--package", "mini-video-me-ui"])
        .args(["--target", "wasm32-unknown-unknown", "--target-dir"])
        .arg(&target)
        // wasm-bindgen reads a section that stripping removes.
        .args(["--config", "profile.release.strip=false"])
        .status()?;
    if !status.success() {
        return Err("the page did not compile".into());
    }

    if dist.exists() {
        fs::remove_dir_all(&dist)?;
    }
    wasm_bindgen_cli_support::Bindgen::new()
        .input_path(target.join("wasm32-unknown-unknown/release/mini_video_me_ui.wasm"))
        .web(true)?
        .typescript(false)
        .generate(&dist)?;

    for entry in fs::read_dir(ui.join("static"))? {
        let entry = entry?;
        fs::copy(entry.path(), dist.join(entry.file_name()))?;
    }

    println!("built {}", dist.display());
    Ok(())
}
