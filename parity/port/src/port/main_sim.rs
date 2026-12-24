//! `facade/main-sim.mjs` in Rust: the same fake desktop, driving `MainProcess`.

use std::{fs, os::unix::fs::MetadataExt, path::Path};

use mini_video_me_core::{
    Action, Bounds, Host, Item, Kind, MainProcess, Platform, Shortcut, ToRenderer, VideoDevice,
    WindowOptions, displays::Display, store::Store,
};
use serde_json::{Value, json};

use super::{DEVICES, Ops};

pub struct Run {
    pub log: Vec<Value>,
    pub file: String,
}

fn display(id: u32, x: f64, y: f64, width: f64, height: f64, menu_bar: f64) -> Display {
    Display {
        id,
        name: None,
        bounds: Bounds {
            x,
            y,
            width,
            height,
        },
        work_area: Bounds {
            x,
            y: y + menu_bar,
            width,
            height: height - menu_bar,
        },
    }
}

fn layout(index: usize) -> Vec<Display> {
    match index {
        0 => vec![display(1, 0.0, 0.0, 1512.0, 982.0, 38.0)],
        1 => vec![
            display(1, 0.0, 0.0, 1512.0, 982.0, 38.0),
            display(3, 1512.0, -98.0, 1920.0, 1080.0, 25.0),
        ],
        _ => vec![
            display(2, 0.0, 0.0, 1920.0, 1080.0, 25.0),
            display(1, -1512.0, 98.0, 1512.0, 982.0, 38.0),
            display(27, 1920.0, 0.0, 2560.0, 1440.0, 25.0),
        ],
    }
}

struct FakeDesktop {
    is_mac: bool,
    displays: Vec<Display>,
    bounds: Bounds,
    log: Vec<Value>,
    menu: Vec<Item>,
    shortcuts: Vec<Shortcut>,
    now: u32,
    resumes_at: Vec<u32>,
    asked: bool,
}

impl FakeDesktop {
    fn note(&mut self, entry: Value) {
        self.log.push(entry);
    }
}

impl Host for FakeDesktop {
    fn displays(&self) -> Vec<Display> {
        self.displays.clone()
    }

    fn system_profiler(&self) -> String {
        json!({ "SPDisplaysDataType": [{ "_name": "Apple M1", "spdisplays_ndrvs": [
            { "_name": "Color LCD", "_spdisplays_displayID": "1", "_spdisplays_pixels": "3024 x 1964" },
            { "_name": "LF24T35", "_spdisplays_displayID": "3", "_spdisplays_pixels": "1920 x 1080" },
            { "_name": "DELL U2720Q", "_spdisplays_displayID": "2", "_spdisplays_pixels": "3840 x 2160" },
        ] }] })
        .to_string()
    }

    fn create_window(&mut self, options: WindowOptions) {
        let WindowOptions {
            has_shadow,
            width,
            height,
        } = options;
        let area = self.displays[0].bounds;
        // `Math.round`: halves go up.
        let center = |start: f64, room: f64, size: f64| (start + (room - size) / 2.0 + 0.5).floor();
        self.bounds = Bounds {
            x: center(area.x, area.width, width),
            y: center(area.y, area.height, height),
            width,
            height,
        };

        self.note(json!(["createWindow", {
            "hasShadow": has_shadow,
            "width": width,
            "height": height,
        }]));
    }

    fn bounds(&self) -> Bounds {
        self.bounds
    }

    fn set_bounds(&mut self, bounds: Bounds) {
        self.bounds = bounds;
        let is_animated = self.is_mac;
        self.note(json!(["setBounds", bounds, is_animated]));
    }

    fn set_position(&mut self, x: f64, y: f64) {
        self.bounds = Bounds {
            x,
            y,
            ..self.bounds
        };
        self.note(json!(["setPosition", x, y]));
    }

    fn set_maximum_size(&mut self, width: f64, height: f64) {
        self.note(json!(["setMaximumSize", width, height]));
    }

    fn set_visible(&mut self, visible: bool) {
        self.note(json!([if visible { "show" } else { "hide" }]));
    }

    fn send(&mut self, message: ToRenderer) {
        self.note(match message {
            ToRenderer::ListCameras => json!(["send", "list-cameras"]),
            ToRenderer::UseCamera(id) => json!(["send", "use-camera", id]),
            ToRenderer::SetTheme(id) => json!(["send", "set-theme", id]),
            ToRenderer::SetLanguage(id) => json!(["send", "set-language", id]),
        });
    }

    fn set_menu(&mut self, items: Vec<Item>) {
        self.note(json!([
            "setMenu",
            items.iter().map(describe).collect::<Vec<_>>()
        ]));
        self.menu = items;
    }

    fn register_shortcut(&mut self, accelerator: &str, shortcut: Shortcut) {
        self.note(json!(["registerShortcut", accelerator]));
        self.shortcuts.push(shortcut);
    }

    fn open_file(&mut self, _path: &Path) {
        self.note(json!(["openPreferencesFile"]));
    }

    fn ask_to_reset(&mut self, question: &str, yes: &str, no: &str) {
        self.asked = true;
        self.note(json!(["confirm", question, [yes, no]]));
    }

    fn resume_watching_later(&mut self) {
        self.resumes_at.push(self.now + 1000);
    }

    fn restart(&mut self) {
        self.note(json!(["relaunch"]));
        self.note(json!(["exit"]));
    }

    fn quit(&mut self) {
        self.note(json!(["quit"]));
    }
}

/// The item as the original writes it in its menu template.
fn describe(item: &Item) -> Value {
    let mut out = json!({
        "label": item.label,
        "type": "button",
        "enabled": true,
        "checked": false,
        "accelerator": null,
        "icon": false,
        "role": null,
        "submenu": null,
    });

    match &item.kind {
        Kind::Title => {
            out["enabled"] = false.into();
            out["icon"] = true.into();
        }
        Kind::Separator => {
            out["type"] = "line".into();
        }
        Kind::Button {
            action,
            accelerator,
        } => {
            out["accelerator"] = json!(accelerator);
            if *action == Action::Quit {
                out["role"] = "quit".into();
            }
        }
        Kind::Choice { is_current, .. } => {
            out["type"] = "choice".into();
            out["enabled"] = (!is_current).into();
            out["checked"] = (*is_current).into();
        }
        Kind::Submenu { items, enabled } => {
            out["type"] = "submenu".into();
            out["enabled"] = (*enabled).into();
            out["submenu"] = items.iter().map(describe).collect();
        }
    }

    out
}

fn clickable(items: &[Item]) -> Vec<(String, Action)> {
    items
        .iter()
        .flat_map(|item| match &item.kind {
            Kind::Button { action, .. } if *action != Action::Quit => {
                vec![(item.label.clone(), action.clone())]
            }
            Kind::Choice {
                action,
                is_current: false,
            } => {
                vec![(item.label.clone(), action.clone())]
            }
            Kind::Submenu {
                items,
                enabled: true,
            } => clickable(items),
            _ => Vec::new(),
        })
        .collect()
}

pub fn run(config: &str, platform: Platform, ops: &str) -> Result<Run, String> {
    scenario(config, platform, ops).map_err(|error| error.to_string())
}

fn scenario(
    config: &str,
    platform: Platform,
    ops: &str,
) -> Result<Run, Box<dyn std::error::Error>> {
    let folder = tempfile::tempdir()?;
    let path = folder.path().join("config.json");
    fs::write(&path, config)?;

    let mut ops = Ops::new(ops);
    let desktop = FakeDesktop {
        is_mac: platform.is_mac(),
        displays: layout(ops.next(3)),
        bounds: Bounds::default(),
        log: Vec::new(),
        menu: Vec::new(),
        shortcuts: Vec::new(),
        now: 0,
        resumes_at: Vec::new(),
        asked: false,
    };

    let mut app = MainProcess::launch(desktop, Store::open(&path, platform)?, platform)?;
    let inode = || fs::metadata(&path).map(|it| it.ino());
    let mut seen = inode()?;

    while !ops.is_done() {
        let op = ops.next(12);
        app.host().note(json!(["op", op]));

        match op {
            0..=5 => {
                let shortcut = app.host().shortcuts[op];
                app.on_shortcut(shortcut)?;
            }
            6 => app.on_toggle_size()?,
            7 => {
                let cameras = DEVICES[..ops.next(4)]
                    .iter()
                    .map(|(id, label)| VideoDevice {
                        id: (*id).into(),
                        label: (*label).into(),
                    });
                app.on_cameras(cameras.collect())?;
            }
            8 => {
                let id = ["", "cam-a", "cam-b", "cam-c"][ops.next(4)];
                app.on_active_camera(id.into())?;
            }
            9 => {
                let count = app.host().displays.len();
                let area = app.host().displays[ops.next(count)].bounds;
                let (right, down) = (ops.next(5) as f64, ops.next(5) as f64);
                let bounds = &mut app.host().bounds;
                bounds.x = area.x + right * 100.0;
                bounds.y = area.y + down * 100.0;
                app.on_window_moved()?;
            }
            10 => {
                let items = clickable(&app.host().menu);
                let (label, action) = items[ops.next(items.len())].clone();
                let answer = ops.next(2);
                app.host().note(json!(["click", label]));
                app.on_menu(action)?;
                if std::mem::take(&mut app.host().asked) && answer == 0 {
                    app.confirm_reset()?;
                }
            }
            _ => {
                app.host().now += 400;
                let now = app.host().now;
                let timers = app.host().resumes_at.len();
                app.host().resumes_at.retain(|at| *at > now);
                if app.host().resumes_at.len() < timers {
                    app.resume_watching();
                }
            }
        }

        if inode()? != seen {
            seen = inode()?;
            let stored: Value = serde_json::from_str(&fs::read_to_string(&path)?)?;
            app.host().note(json!(["stored", stored]));
            app.on_store_file_changed();
        }
    }

    Ok(Run {
        log: std::mem::take(&mut app.host().log),
        file: fs::read_to_string(&path)?,
    })
}
