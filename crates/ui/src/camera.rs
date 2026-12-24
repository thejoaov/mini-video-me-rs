//! Cameras, through the webview's `navigator.mediaDevices`.

use js_sys::{Array, Object, Reflect};
use mini_video_me_core::VideoDevice;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    HtmlVideoElement, MediaDeviceInfo, MediaDeviceKind, MediaDevices, MediaStream,
    MediaStreamConstraints, MediaStreamTrack, Window,
};

/// `None` in webviews built without camera support, which some Linux distributions ship.
pub fn devices(window: &Window) -> Option<MediaDevices> {
    let devices = window.navigator().media_devices().ok()?;
    (!devices.is_undefined()).then_some(devices)
}

pub async fn list(window: &Window) -> Result<Vec<VideoDevice>, JsValue> {
    let devices = devices(window).ok_or("no camera support")?;
    let found: Array = JsFuture::from(devices.enumerate_devices()?)
        .await?
        .unchecked_into();

    Ok(found
        .iter()
        .map(|it| it.unchecked_into::<MediaDeviceInfo>())
        .filter(|it| it.kind() == MediaDeviceKind::Videoinput)
        .map(|it| VideoDevice {
            id: it.device_id(),
            label: it.label(),
        })
        .collect())
}

/// Opens a camera as close as it gets to `size`: width, height and frame rate.
pub async fn open(
    window: &Window,
    id: Option<&str>,
    size: (f64, f64, f64),
) -> Result<MediaStream, JsValue> {
    let video = Object::new();
    let (width, height, frame_rate) = size;
    for (name, value) in [
        ("width", width),
        ("height", height),
        ("frameRate", frame_rate),
    ] {
        Reflect::set(&video, &name.into(), &value.into())?;
    }
    if let Some(id) = id {
        Reflect::set(&video, &"deviceId".into(), &id.into())?;
    }

    let constraints = MediaStreamConstraints::new();
    constraints.set_video(&video);

    let devices = devices(window).ok_or("no camera support")?;
    let stream = JsFuture::from(devices.get_user_media_with_constraints(&constraints)?).await?;
    Ok(stream.unchecked_into())
}

pub fn is_not_found(error: &JsValue) -> bool {
    Reflect::get(error, &"name".into()).is_ok_and(|name| name == "NotFoundError")
}

pub fn show(video: &HtmlVideoElement, stream: &MediaStream) {
    let previous = video.src_object();
    video.set_src_object(Some(stream));
    if let Some(previous) = previous {
        close(&previous);
    }
}

pub fn clear(video: &HtmlVideoElement) {
    if let Some(stream) = video.src_object() {
        close(&stream);
    }
    video.set_src_object(None);
}

pub fn close(stream: &MediaStream) {
    for track in stream.get_tracks() {
        track.unchecked_into::<MediaStreamTrack>().stop();
    }
}
