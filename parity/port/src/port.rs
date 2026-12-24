//! The Rust port of `facade/index.ts`: the same scenarios, run on `mini-video-me-core`.

#![forbid(unsafe_code)]

mod main_sim;
mod renderer_sim;

use mini_video_me_core::{Platform, displays, keyboard};

fn platform(is_mac: bool) -> Platform {
    if is_mac {
        Platform::Mac
    } else {
        Platform::Other
    }
}

/// Reads a string as UTF-16 units: every string is a valid scenario. Capped so runs stay short.
struct Ops(std::vec::IntoIter<u16>);

impl Ops {
    fn new(ops: &str) -> Self {
        Self(ops.encode_utf16().take(64).collect::<Vec<_>>().into_iter())
    }

    fn is_done(&self) -> bool {
        self.0.len() == 0
    }

    fn next(&mut self, n: usize) -> usize {
        self.0.next().map_or(0, |unit| usize::from(unit) % n)
    }
}

const DEVICES: [(&str, &str); 3] = [
    ("cam-a", "FaceTime HD Camera"),
    ("cam-b", "OBS Virtual Camera"),
    ("cam-c", "Câmera do iPhone"),
];

/// Port of `normalizeShortcutKey` (`facade/index.ts:14`).
pub fn normalize_shortcut_key(key: String, is_mac: bool) -> Result<String, String> {
    Ok(keyboard::normalize(&key, platform(is_mac)))
}

/// Port of `hexToDecimal` (`facade/index.ts:19`).
pub fn hex_to_decimal(hex: String) -> Result<f64, String> {
    Ok(displays::hex_to_decimal(&hex))
}

/// Port of `configAfterLaunch` (`facade/index.ts:24`).
pub async fn config_after_launch(config: String, is_mac: bool) -> Result<String, String> {
    Ok(main_sim::run(&config, platform(is_mac), "")?.file)
}

/// Port of `mainProcess` (`facade/index.ts:29`).
pub async fn main_process(
    config: String,
    is_mac: bool,
    ops: String,
) -> Result<serde_json::Value, String> {
    Ok(main_sim::run(&config, platform(is_mac), &ops)?.log.into())
}

/// Port of `renderer` (`facade/index.ts:34`).
pub async fn renderer(
    config: String,
    is_mac: bool,
    ops: String,
) -> Result<serde_json::Value, String> {
    let launched = main_sim::run(&config, platform(is_mac), "")?.file;
    let config = serde_json::from_str(&launched).map_err(|error| error.to_string())?;

    Ok(renderer_sim::run(&config, platform(is_mac), &ops).into())
}
