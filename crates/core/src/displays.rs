//! Monitors, and the names macOS gives them.

use serde_json::Value;

use crate::Bounds;

/// A monitor as the windowing system reports it, in logical pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Display {
    pub id: u32,
    pub name: Option<String>,
    pub bounds: Bounds,
    pub work_area: Bounds,
}

/// What `system_profiler` knows about a monitor. Its size is in physical pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    id: f64,
    name: Option<String>,
    size: (f64, f64),
}

/// Reads the output of `system_profiler -json SPDisplaysDataType`.
pub fn parse_system_profiler(output: &str) -> Vec<Profile> {
    let data: Value = serde_json::from_str(output).unwrap_or_default();
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();

    list(&data["SPDisplaysDataType"])
        .iter()
        .flat_map(|adapter| list(&adapter["spdisplays_ndrvs"]))
        .map(|display| Profile {
            id: hex_to_decimal(
                display["_spdisplays_displayID"]
                    .as_str()
                    .unwrap_or_default(),
            ),
            name: display["_name"].as_str().map(str::to_owned),
            size: parse_size(display["_spdisplays_pixels"].as_str().unwrap_or_default()),
        })
        .collect()
}

/// `3024 x 1964` as a pair of numbers.
fn parse_size(pixels: &str) -> (f64, f64) {
    let mut numbers = pixels
        .split(|it: char| !it.is_ascii_digit())
        .filter(|it| !it.is_empty())
        .filter_map(|it| it.parse().ok());

    match (numbers.next(), numbers.next()) {
        (Some(width), Some(height)) => (width, height),
        _ => (0.0, 0.0),
    }
}

/// `parseInt(hex, 16)`
pub fn hex_to_decimal(hex: &str) -> f64 {
    let hex = hex.trim_start_matches(|it: char| it.is_whitespace() || it == '\u{feff}');
    let (sign, hex) = match hex.strip_prefix('-') {
        Some(rest) => (-1.0, rest),
        None => (1.0, hex.strip_prefix('+').unwrap_or(hex)),
    };
    let hex = hex
        .strip_prefix("0x")
        .or_else(|| hex.strip_prefix("0X"))
        .unwrap_or(hex);

    let digits: Vec<u32> = hex.chars().map_while(|it| it.to_digit(16)).collect();
    if digits.is_empty() {
        return f64::NAN;
    }

    sign * digits
        .into_iter()
        .fold(0.0, |total, digit| total * 16.0 + f64::from(digit))
}

/// How a monitor is listed in the tray menu: `LF24T35 (1920x1080)`.
pub fn describe(display: &Display, profiles: &[Profile]) -> String {
    let profile = profiles.iter().find(|it| it.id == f64::from(display.id));

    let name = match profile {
        Some(profile) => profile.name.as_ref(),
        None => display.name.as_ref(),
    }
    .filter(|name| !name.is_empty())
    .cloned()
    .unwrap_or_else(|| display.id.to_string());

    let (width, height) =
        profile.map_or((display.bounds.width, display.bounds.height), |it| it.size);

    format!("{name} ({width}x{height})")
}

/// The monitor holding a point, or else the closest one.
pub fn nearest(displays: &[Display], x: f64, y: f64) -> Option<&Display> {
    let distance = |it: &Display| {
        let Bounds {
            x: left,
            y: top,
            width,
            height,
        } = it.bounds;
        let dx = (left - x).max(x - (left + width - 1.0)).max(0.0);
        let dy = (top - y).max(y - (top + height - 1.0)).max(0.0);
        dx * dx + dy * dy
    };

    displays
        .iter()
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
}

/// The monitor that shows most of a rectangle; the primary one when none does.
pub fn matching(displays: &[Display], rect: Bounds) -> Option<&Display> {
    let overlap = |it: &Display| {
        let area = it.bounds;
        let width = (area.x + area.width).min(rect.x + rect.width) - area.x.max(rect.x);
        let height = (area.y + area.height).min(rect.y + rect.height) - area.y.max(rect.y);
        width.max(0.0) * height.max(0.0)
    };

    displays.iter().reduce(|best, it| {
        if overlap(it) > overlap(best) {
            it
        } else {
            best
        }
    })
}
