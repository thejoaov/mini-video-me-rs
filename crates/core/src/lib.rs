//! The behavior of [Mini Video Me](https://github.com/maykbrito/mini-video-me) by Mayk Brito,
//! ported to Rust without any window, webview or camera attached.
//!
//! * [`MainProcess`] is what ran in Electron's main process: tray menu, shortcuts, window
//!   movement and the preferences file. It acts through the [`Host`] trait.
//! * [`Renderer`] is what ran in the page: camera state, shapes, themes and key presses. It
//!   answers every event with [`Effect`]s for the page to carry out.
//!
//! `parity/` replays recordings of the original against both.

#![forbid(unsafe_code)]

pub mod displays;
pub mod i18n;
pub mod js;
pub mod keyboard;
mod main_process;
mod menu;
mod renderer;
mod screen;
pub mod store;
pub mod themes;

pub use main_process::{Host, MainProcess, Shortcut, ToRenderer, WindowOptions};
pub use menu::{Action, Item, Kind};
pub use renderer::{Capture, Effect, Lookup, Renderer, Session, VideoView, View};
pub use screen::{Bounds, Edge, Movement, ScreenModule, Size};

pub const TITLE: &str = "Mini Video Me";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The original asks one question about the platform: is it a Mac?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Mac,
    Other,
}

impl Platform {
    pub const CURRENT: Self = if cfg!(target_os = "macos") {
        Self::Mac
    } else {
        Self::Other
    };

    pub fn is_mac(self) -> bool {
        self == Self::Mac
    }
}

/// A camera, as the page reports it to the tray menu.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct VideoDevice {
    pub id: String,
    pub label: String,
}
