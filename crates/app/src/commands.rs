//! What the page can ask for.

use mini_video_me_core::{Action, VideoDevice, store::Store};
use serde_json::{Map, Value};
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_opener::OpenerExt;

use crate::events::{Event, send};

#[tauri::command]
pub fn preferences(store: State<Store>) -> Result<Map<String, Value>, String> {
    store.read().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn cameras(app: AppHandle, cameras: Vec<VideoDevice>) {
    send(&app, Event::Cameras(cameras));
}

#[tauri::command]
pub fn active_camera(app: AppHandle, id: String) {
    send(&app, Event::ActiveCamera(id));
}

#[tauri::command]
pub fn toggle_window_size(app: AppHandle) {
    send(&app, Event::ToggleSize);
}

#[tauri::command]
pub fn open_preferences(app: AppHandle) {
    send(&app, Event::OpenPreferences);
}

#[tauri::command]
pub fn start_dragging(window: WebviewWindow) -> tauri::Result<()> {
    window.start_dragging()
}

#[tauri::command]
pub fn open_preferences_file(app: AppHandle, store: State<Store>) -> Result<(), String> {
    app.opener()
        .open_path(store.path().to_string_lossy(), None::<&str>)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn reset_preferences(app: AppHandle) {
    send(&app, Event::Menu(Action::ResetPreferences));
}

/// `changes` holds the new values by where they are in the file, such as `/screen/large/width`.
#[tauri::command]
pub fn save_preferences(
    app: AppHandle,
    store: State<Store>,
    changes: Map<String, Value>,
) -> Result<(), String> {
    store.update(changes).map_err(|error| error.to_string())?;
    send(&app, Event::PreferencesSaved);
    Ok(())
}

/// Lets the settings window hear the keys of a shortcut that is already in use.
#[tauri::command]
pub fn pause_shortcuts(app: AppHandle, paused: bool) {
    send(&app, Event::PauseShortcuts(paused));
}
