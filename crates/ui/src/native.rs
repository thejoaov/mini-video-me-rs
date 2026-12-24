//! The other side: commands the app offers and events it sends.

use mini_video_me_core::VideoDevice;
use serde::Serialize;
use serde_json::{Map, Value, json};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(command: &str, arguments: JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], catch)]
    async fn listen(event: &str, handler: &JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = console, js_name = error)]
    pub fn log_error(error: &JsValue);
}

pub async fn preferences() -> Result<Value, JsValue> {
    let preferences = invoke("preferences", JsValue::UNDEFINED).await?;
    Ok(serde_wasm_bindgen::from_value(preferences)?)
}

async fn ask(command: &str, arguments: Value) -> Result<JsValue, JsValue> {
    let arguments = arguments.serialize(&serde_wasm_bindgen::Serializer::json_compatible())?;
    invoke(command, arguments).await
}

/// `changes` is keyed by where each value is in the file, such as `/screen/large/width`.
pub async fn save_preferences(changes: &Map<String, Value>) -> Result<(), JsValue> {
    ask("save_preferences", json!({ "changes": changes })).await?;
    Ok(())
}

fn call(command: &'static str, arguments: Value) {
    spawn_local(async move {
        if let Err(error) = ask(command, arguments).await {
            log_error(&error);
        }
    });
}

pub fn send_cameras(cameras: &[VideoDevice]) {
    call("cameras", json!({ "cameras": cameras }));
}

pub fn send_active_camera(id: &str) {
    call("active_camera", json!({ "id": id }));
}

pub fn toggle_window_size() {
    call("toggle_window_size", json!({}));
}

pub fn open_preferences() {
    call("open_preferences", json!({}));
}

pub fn open_preferences_file() {
    call("open_preferences_file", json!({}));
}

pub fn reset_preferences() {
    call("reset_preferences", json!({}));
}

pub fn pause_shortcuts(paused: bool) {
    call("pause_shortcuts", json!({ "paused": paused }));
}

pub fn start_dragging() {
    call("start_dragging", json!({}));
}

fn on(event: &'static str, handle: impl Fn(Value) + 'static) {
    let handler = Closure::<dyn FnMut(JsValue)>::new(move |event: JsValue| {
        let payload = js_sys::Reflect::get(&event, &"payload".into()).unwrap_or_default();
        handle(serde_wasm_bindgen::from_value(payload).unwrap_or_default());
    })
    .into_js_value();

    spawn_local(async move {
        if let Err(error) = listen(event, &handler).await {
            log_error(&error);
        }
    });
}

pub fn on_list_cameras(handle: impl Fn(Value) + 'static) {
    on("list-cameras", handle);
}

pub fn on_use_camera(handle: impl Fn(Value) + 'static) {
    on("use-camera", handle);
}

pub fn on_set_theme(handle: impl Fn(Value) + 'static) {
    on("set-theme", handle);
}

pub fn on_set_language(handle: impl Fn(Value) + 'static) {
    on("set-language", handle);
}
