//! The settings window: every preference, without having to edit the file.

use std::{path::Path, thread};

use mini_video_me_core::{Platform, i18n::Languages, store::Store};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use crate::events::{Event, send};

const WINDOW: &str = "settings";

pub fn open(app: &AppHandle, preferences: &Path) {
    let title = title(preferences).unwrap_or_else(|| "Settings".to_owned());
    let app = app.clone();

    // Windows hangs when a window is created while it handles an event.
    thread::spawn(move || {
        if let Err(error) = show(&app, &title) {
            eprintln!("{error}");
        }
    });
}

fn title(preferences: &Path) -> Option<String> {
    let store = Store::open(preferences, Platform::CURRENT).ok()?;
    let languages = Languages::new(Some(&store.get("customLanguages").ok()?));
    let language = store.get("language").ok()?;
    Some(languages.term("settings", language.as_str().unwrap_or("default")))
}

fn show(app: &AppHandle, title: &str) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(WINDOW) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }

    let window = WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::App("settings.html".into()))
        .title(title)
        .inner_size(620.0, 680.0)
        .min_inner_size(520.0, 420.0)
        .center()
        .focused(true)
        .build()?;

    let app = app.clone();
    window.on_window_event(move |event| {
        // Closed while a shortcut was being recorded, it would leave them all off.
        if let WindowEvent::Destroyed = event {
            send(&app, Event::PauseShortcuts(false));
        }
    });
    window.set_focus()
}
