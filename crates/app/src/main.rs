//! Mini Video Me on Tauri: a window with the system's own webview, a tray icon and a few global
//! shortcuts. What they do is decided in `mini-video-me-core`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accelerator;
mod commands;
mod desktop;
mod events;
#[cfg(target_os = "macos")]
mod macos;
mod settings;
mod tray;
mod watcher;

use std::{env, error::Error, path::PathBuf};

use mini_video_me_core::{MainProcess, Platform, store::Store};
use tauri::{App, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

use crate::{desktop::Desktop, events::Events};

fn main() {
    let app = tauri::Builder::default()
        // First, so a second copy leaves before it does anything.
        .plugin(tauri_plugin_single_instance::init(|_, _, _| {}))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::preferences,
            commands::cameras,
            commands::active_camera,
            commands::toggle_window_size,
            commands::open_preferences,
            commands::open_preferences_file,
            commands::reset_preferences,
            commands::save_preferences,
            commands::pause_shortcuts,
            commands::start_dragging,
        ])
        .setup(|app| {
            if let Err(error) = launch(app) {
                // Most likely a preference of the wrong type: say which, then leave.
                app.dialog()
                    .message(error.to_string())
                    .title(mini_video_me_core::TITLE)
                    .kind(MessageDialogKind::Error)
                    .blocking_show();
                return Err(error);
            }
            Ok(())
        })
        .build(tauri::generate_context!());

    let app = match app {
        Ok(app) => app,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    };

    app.run(|_app, _event| {
        #[cfg(target_os = "macos")]
        match _event {
            // Apps outlive their windows on macOS.
            tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } => api.prevent_exit(),
            // A click on the dock icon brings the window back.
            tauri::RunEvent::Reopen { .. } => match _app.get_webview_window(desktop::WINDOW) {
                Some(window) => {
                    let _ = window.unminimize();
                }
                None => _app.request_restart(),
            },
            _ => {}
        }
    });
}

fn launch(app: &App) -> Result<(), Box<dyn Error>> {
    let store = Store::open(preferences_path(app)?, Platform::CURRENT)?;

    app.manage(store.clone());
    app.manage(Events::default());

    let desktop = Desktop::new(app.handle())?;
    events::launch(app.handle(), || {
        MainProcess::launch(desktop, store.clone(), Platform::CURRENT)
    })?;

    watcher::watch(app.handle(), store.path())?;
    Ok(())
}

/// The very file the original uses, so its preferences carry over.
fn preferences_path(app: &App) -> tauri::Result<PathBuf> {
    match env::var_os("MINI_VIDEO_ME_CONFIG") {
        Some(path) => Ok(path.into()),
        None => Ok(app.path().config_dir()?.join("mini-video-me/config.json")),
    }
}
