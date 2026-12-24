//! `facade/renderer-sim.mjs` in Rust: the same fake cameras and clock, driving `Renderer`.

use std::collections::VecDeque;

use mini_video_me_core::{Capture, Effect, Platform, Renderer, VideoDevice, keyboard::KeyPress};
use serde_json::{Value, json};

use super::{DEVICES, Ops};

const THEMES: [&str; 6] = ["aura", "borderless", "default", "yellow", "custom", "nope"];
const LANGUAGES: [&str; 5] = ["default", "pt_br", "es", "custom", "nope"];

/// Key, code and the modifiers held: `m`eta, `c`ontrol, `s`hift, `a`lt.
const KEYS: [(&str, &str, &str); 17] = [
    ("ArrowUp", "ArrowUp", ""),
    ("ArrowDown", "ArrowDown", ""),
    ("ArrowLeft", "ArrowLeft", ""),
    ("ArrowRight", "ArrowRight", ""),
    ("=", "Equal", ""),
    ("-", "Minus", ""),
    ("/", "Slash", ""),
    ("o", "KeyO", ""),
    ("O", "KeyO", ""),
    ("O", "KeyO", "s"),
    ("r", "KeyR", ""),
    ("Backspace", "Backspace", ""),
    (" ", "Space", ""),
    (",", "Comma", "m"),
    (",", "Comma", "c"),
    ("Meta", "MetaLeft", "m"),
    ("x", "KeyX", "a"),
];

enum Timer {
    Search(mini_video_me_core::Session),
    GiveUp(mini_video_me_core::Session),
    HideCursor,
}

struct FakePage {
    renderer: Renderer,
    log: Vec<Value>,
    plugged: Vec<VideoDevice>,
    is_busy: bool,
    now: u32,
    timers: Vec<(u32, Timer)>,
    /// The camera on screen, and the element it is on.
    stream: Option<(u32, String)>,
}

impl FakePage {
    fn open_camera(&mut self, id: Option<&str>) -> Result<String, bool> {
        let (width, height, frame_rate) = self.renderer.capture_size;
        self.log
            .push(json!(["getUserMedia", id, width, height, frame_rate]));

        let Some(first) = self.plugged.first() else {
            return Err(true);
        };
        if self.is_busy {
            return Err(false);
        }
        let chosen = self.plugged.iter().find(|it| Some(it.id.as_str()) == id);
        Ok(chosen.unwrap_or(first).id.clone())
    }

    fn on_opened(&mut self, id: Option<&str>, reason: Capture) -> Vec<Effect> {
        match self.open_camera(id) {
            Ok(stream) => {
                let (is_shown, effects) = self.renderer.on_stream(reason);
                if let (true, Some(video)) = (is_shown, self.renderer.view().video) {
                    self.stream = Some((video.element, stream));
                }
                effects
            }
            Err(is_not_found) => self.renderer.on_stream_error(reason, is_not_found),
        }
    }

    fn run(&mut self, effects: Vec<Effect>) {
        let mut queue = VecDeque::from(effects);
        let mut attempts = VecDeque::new();

        loop {
            let Some(effect) = queue.pop_front() else {
                let Some(session) = attempts.pop_front() else {
                    return;
                };
                queue.extend(self.renderer.open(session));
                continue;
            };

            match effect {
                Effect::ListCameras(reason) => {
                    queue.extend(self.renderer.on_cameras(self.plugged.clone(), reason));
                }
                Effect::OpenCamera { id, reason } => {
                    queue.extend(self.on_opened(id.as_deref(), reason));
                }
                Effect::Open(session) => attempts.push_back(session),
                Effect::StartSearching(session) => {
                    self.timers.push((self.now + 1000, Timer::Search(session)));
                }
                Effect::StopSearching => {
                    self.timers
                        .retain(|(_, it)| !matches!(it, Timer::Search(_)));
                }
                Effect::GiveUpLater(session) => {
                    self.timers.push((self.now + 3000, Timer::GiveUp(session)));
                }
                Effect::HideCursorLater => {
                    self.timers
                        .retain(|(_, it)| !matches!(it, Timer::HideCursor));
                    self.timers.push((self.now + 1000, Timer::HideCursor));
                }
                Effect::SendActiveCamera(id) => {
                    self.log.push(json!(["sendActiveVideoInputId", id]));
                }
                Effect::SendCameras(cameras) => {
                    let ids: Vec<_> = cameras.into_iter().map(|it| it.id).collect();
                    self.log.push(json!(["sendVideoInputDeviceList", ids]));
                }
                Effect::ToggleWindowSize => self.log.push(json!(["toggleWindowSize"])),
                Effect::OpenPreferences => self.log.push(json!(["openPreferencesFile"])),
            }
        }
    }

    fn advance(&mut self, time: u32) {
        let limit = self.now + time;

        while let Some(next) = (0..self.timers.len())
            .filter(|at| self.timers[*at].0 <= limit)
            .min_by_key(|at| self.timers[*at].0)
        {
            let (at, timer) = self.timers.remove(next);
            self.now = at;

            match timer {
                Timer::Search(session) => {
                    self.timers
                        .push((at + 1000, Timer::Search(session.clone())));
                    let effects = self.renderer.on_search_tick(session);
                    self.run(effects);
                }
                Timer::GiveUp(session) => self.renderer.on_not_found(&session),
                Timer::HideCursor => self.renderer.on_mouse_idle(),
            }
        }

        self.now = limit;
    }

    fn snapshot(&mut self) {
        let view = self.renderer.view();
        let variable = |name: &str| {
            let found = view.variables.iter().find(|(it, _)| *it == name);
            found.map_or("", |(_, value)| value).to_owned()
        };
        let stream = |element: u32| {
            let on_screen = self.stream.as_ref().filter(|(it, _)| *it == element);
            on_screen.map(|(_, id)| id.clone())
        };

        let variables = [
            "--border-color",
            "--border-width",
            "--text-color",
            "--clip-path",
        ];
        let entry = json!(["screen", {
            "status": view.message,
            "video": view.video.as_ref().map(|it| json!({
                "transform": it.transform,
                "stream": stream(it.element),
            })),
            "isFramed": view.video.as_ref().is_some_and(|it| it.is_framed),
            "vars": variables.map(variable).to_vec(),
            "cursor": view.cursor,
        }]);
        self.log.push(entry);
    }
}

fn devices(count: usize) -> Vec<VideoDevice> {
    DEVICES[..count.min(DEVICES.len())]
        .iter()
        .map(|(id, label)| VideoDevice {
            id: (*id).into(),
            label: (*label).into(),
        })
        .collect()
}

pub fn run(config: &Value, platform: Platform, ops: &str) -> Vec<Value> {
    let mut ops = Ops::new(ops);
    let plugged = devices(ops.next(4));
    let (renderer, effects) = Renderer::new(config, platform);

    let mut page = FakePage {
        renderer,
        log: Vec::new(),
        plugged,
        is_busy: false,
        now: 0,
        timers: Vec::new(),
        stream: None,
    };
    page.run(effects);
    page.snapshot();

    while !ops.is_done() {
        let op = ops.next(14);
        page.log.push(json!(["op", op]));

        let effects = match op {
            0..=2 => {
                page.advance([1000, 3000, 250][op]);
                Vec::new()
            }
            3 => {
                page.plugged = devices(page.plugged.len() + 1);
                page.renderer.on_devices_changed()
            }
            4 => {
                page.plugged = page.plugged.split_off(page.plugged.len().min(1));
                page.renderer.on_devices_changed()
            }
            5 => {
                page.is_busy = !page.is_busy;
                Vec::new()
            }
            6..=8 => {
                let (key, code, held) = KEYS[ops.next(KEYS.len())];
                let event = KeyPress {
                    key: key.into(),
                    code: code.into(),
                    meta: held.contains('m'),
                    alt: held.contains('a'),
                    control: held.contains('c'),
                    shift: held.contains('s'),
                };
                page.renderer.on_key(&event).unwrap_or_default()
            }
            9 if ops.next(2) == 1 => page.renderer.on_mouse_move(),
            9 => page.renderer.on_double_click(),
            10 => {
                page.renderer
                    .set_theme(&THEMES[ops.next(THEMES.len())].into());
                Vec::new()
            }
            11 => {
                page.renderer
                    .set_language(&LANGUAGES[ops.next(LANGUAGES.len())].into());
                Vec::new()
            }
            12 => page
                .renderer
                .use_camera(DEVICES[ops.next(DEVICES.len())].0.into()),
            _ => page.renderer.send_cameras(),
        };

        page.run(effects);
        page.snapshot();
    }

    page.log
}
