//! What the page can ask for.

use mini_video_me_core::{VideoDevice, store::Store};
use serde_json::{Map, Value};
use tauri::{AppHandle, State, WebviewWindow};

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
