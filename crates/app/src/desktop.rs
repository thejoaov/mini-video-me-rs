//! The real desktop behind [`Host`].

use std::{path::Path, thread, time::Duration};

use mini_video_me_core::{
    Bounds, Host, Item, Shortcut, TITLE, ToRenderer, WindowOptions, displays::Display,
};
use tauri::{
    AppHandle, Emitter, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
    webview::{PermissionKind, PermissionResponse},
};
#[cfg(not(target_os = "macos"))]
use tauri::{LogicalPosition, LogicalSize};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::{
    accelerator,
    events::{Event, send},
    settings,
    tray::Tray,
};

pub const WINDOW: &str = "main";

pub struct Desktop {
    app: AppHandle,
    tray: Tray,
    window: Option<WebviewWindow>,
}

impl Desktop {
    pub fn new(app: &AppHandle) -> tauri::Result<Self> {
        Ok(Self {
            app: app.clone(),
            tray: Tray::new(app)?,
            window: None,
        })
    }

    pub fn unregister_shortcuts(&self) {
        if let Err(error) = self.app.global_shortcut().unregister_all() {
            eprintln!("{error}");
        }
    }

    /// The window is still there when the app starts over with new settings.
    fn try_reuse_window(
        &self,
        window: &WebviewWindow,
        options: WindowOptions,
    ) -> tauri::Result<()> {
        self.unregister_shortcuts();

        window.set_shadow(options.has_shadow)?;
        #[cfg(target_os = "macos")]
        crate::macos::center(window, options.width, options.height);
        #[cfg(not(target_os = "macos"))]
        window.set_size(LogicalSize::new(options.width, options.height))?;
        window.show()?;
        window.reload()
    }

    fn try_create_window(&mut self, options: WindowOptions) -> tauri::Result<()> {
        if let Some(window) = &self.window {
            return self.try_reuse_window(window, options);
        }
        let WindowOptions {
            has_shadow,
            width,
            height,
        } = options;

        let create = || {
            WebviewWindowBuilder::new(&self.app, WINDOW, WebviewUrl::default())
                .title(TITLE)
                .inner_size(width, height)
                .center()
                .decorations(false)
                .transparent(true)
                .shadow(has_shadow)
                .resizable(false)
                .maximizable(false)
                .minimizable(false)
                .always_on_top(true)
                .visible_on_all_workspaces(true)
                .accept_first_mouse(true)
                // The page is ours: only the system's own question about the camera is left.
                .on_permission_request(|_, permission| match permission {
                    PermissionKind::Camera => PermissionResponse::Allow,
                    _ => PermissionResponse::Deny,
                })
                .build()
        };

        #[cfg(not(target_os = "macos"))]
        let window = create()?;
        #[cfg(target_os = "macos")]
        let window = crate::macos::create_overlay(&self.app, create)?;
        // Tauri leaves the window a pixel taller than asked for.
        #[cfg(target_os = "macos")]
        crate::macos::center(&window, width, height);

        // WebKitGTK keeps cameras off unless told otherwise, and only looks when a page loads.
        #[cfg(target_os = "linux")]
        window.with_webview(|webview| {
            use webkit2gtk::{SettingsExt, WebViewExt};

            let webview = webview.inner();
            if let Some(settings) = webview.settings() {
                settings.set_enable_media_stream(true);
                settings.set_media_playback_requires_user_gesture(false);
            }
            webview.reload();
        })?;

        let app = self.app.clone();
        window.on_window_event(move |event| {
            if let WindowEvent::Moved(_) = event {
                send(&app, Event::WindowMoved);
            }
        });

        self.window = Some(window);
        Ok(())
    }
}

impl Host for Desktop {
    #[cfg(target_os = "macos")]
    fn displays(&self) -> Vec<Display> {
        crate::macos::displays()
    }

    #[cfg(not(target_os = "macos"))]
    fn displays(&self) -> Vec<Display> {
        let mut monitors = self.app.available_monitors().unwrap_or_default();
        if let Ok(Some(primary)) = self.app.primary_monitor() {
            monitors.sort_by_key(|it| it.position() != primary.position());
        }

        monitors
            .iter()
            .map(|monitor| {
                let scale = monitor.scale_factor();
                let area = monitor.work_area();
                let logical = |position: tauri::PhysicalPosition<i32>,
                               size: tauri::PhysicalSize<u32>| {
                    let position = position.to_logical::<f64>(scale);
                    let size = size.to_logical::<f64>(scale);
                    Bounds {
                        x: position.x,
                        y: position.y,
                        width: size.width,
                        height: size.height,
                    }
                };

                Display {
                    id: id_of(monitor),
                    name: monitor.name().cloned(),
                    bounds: logical(*monitor.position(), *monitor.size()),
                    work_area: logical(area.position, area.size),
                }
            })
            .collect()
    }

    fn system_profiler(&self) -> String {
        std::process::Command::new("/usr/sbin/system_profiler")
            .args(["-json", "SPDisplaysDataType"])
            .output()
            .map(|it| String::from_utf8_lossy(&it.stdout).into_owned())
            .unwrap_or_default()
    }

    fn create_window(&mut self, options: WindowOptions) {
        report(self.try_create_window(options));
    }

    #[cfg(target_os = "macos")]
    fn bounds(&self) -> Bounds {
        self.window
            .as_ref()
            .map(crate::macos::bounds)
            .unwrap_or_default()
    }

    #[cfg(not(target_os = "macos"))]
    fn bounds(&self) -> Bounds {
        let read = |window: &WebviewWindow| -> tauri::Result<Bounds> {
            let scale = window.scale_factor()?;
            let position = window.outer_position()?.to_logical::<f64>(scale);
            let size = window.inner_size()?.to_logical::<f64>(scale);
            Ok(Bounds {
                x: position.x,
                y: position.y,
                width: size.width,
                height: size.height,
            })
        };
        self.window
            .as_ref()
            .and_then(|it| read(it).ok())
            .unwrap_or_default()
    }

    #[cfg(target_os = "macos")]
    fn set_bounds(&mut self, bounds: Bounds) {
        if let Some(window) = &self.window {
            crate::macos::set_bounds(window, bounds, true);
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn set_bounds(&mut self, bounds: Bounds) {
        if let Some(window) = &self.window {
            if self.bounds().width != bounds.width || self.bounds().height != bounds.height {
                report(window.set_size(LogicalSize::new(bounds.width, bounds.height)));
            }
            report(window.set_position(LogicalPosition::new(bounds.x, bounds.y)));
        }
    }

    fn set_position(&mut self, x: f64, y: f64) {
        #[cfg(target_os = "macos")]
        if let Some(window) = &self.window {
            crate::macos::set_bounds(
                window,
                Bounds {
                    x,
                    y,
                    ..self.bounds()
                },
                false,
            );
        }
        #[cfg(not(target_os = "macos"))]
        if let Some(window) = &self.window {
            report(window.set_position(LogicalPosition::new(x, y)));
        }
    }

    /// People can't resize the window, and unlike Electron, Tauri does not limit the app itself.
    fn set_maximum_size(&mut self, _width: f64, _height: f64) {}

    fn set_visible(&mut self, visible: bool) {
        if let Some(window) = &self.window {
            report(if visible {
                window.show().and_then(|()| window.set_focus())
            } else {
                window.hide()
            });
        }
    }

    fn send(&mut self, message: ToRenderer) {
        report(match message {
            ToRenderer::ListCameras => self.app.emit("list-cameras", ()),
            ToRenderer::UseCamera(id) => self.app.emit("use-camera", id),
            ToRenderer::SetTheme(id) => self.app.emit("set-theme", id),
            ToRenderer::SetLanguage(id) => self.app.emit("set-language", id),
        });
    }

    fn set_menu(&mut self, items: Vec<Item>) {
        report(self.tray.set_menu(items));
    }

    fn register_shortcut(&mut self, accelerator: &str, shortcut: Shortcut) {
        let keys = accelerator::from_electron(accelerator);
        let registered =
            self.app
                .global_shortcut()
                .on_shortcut(keys.as_str(), move |app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        send(app, Event::Shortcut(shortcut));
                    }
                });

        // Another app may own these keys already.
        if let Err(error) = registered {
            eprintln!("shortcut {accelerator}: {error}");
        }
    }

    /// The original opens the file itself. Here it is a click away, in the settings window.
    fn open_file(&mut self, path: &Path) {
        settings::open(&self.app, path);
    }

    fn ask_to_reset(&mut self, question: &str, yes: &str, no: &str) {
        let app = self.app.clone();
        // macOS sheets have no title bar: the question itself goes in bold, as in the original.
        let (title, message) = if cfg!(target_os = "macos") {
            (question, "")
        } else {
            (TITLE, question)
        };
        let mut dialog = self.app.dialog().message(message).title(title).buttons(
            MessageDialogButtons::OkCancelCustom(yes.to_owned(), no.to_owned()),
        );
        if let Some(window) = &self.window {
            dialog = dialog.parent(window);
        }
        dialog.show(move |confirmed| {
            if confirmed {
                send(&app, Event::ResetConfirmed);
            }
        });
    }

    fn resume_watching_later(&mut self) {
        let app = self.app.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(1));
            send(&app, Event::ResumeWatching);
        });
    }

    fn restart(&mut self) {
        self.app.request_restart();
    }

    fn quit(&mut self) {
        self.app.exit(0);
    }
}

fn report(result: tauri::Result<()>) {
    if let Err(error) = result {
        eprintln!("{error}");
    }
}

/// Tauri has no ids for monitors, but their names don't change while they are plugged in.
#[cfg(not(target_os = "macos"))]
fn id_of(monitor: &tauri::Monitor) -> u32 {
    use std::hash::{DefaultHasher, Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    monitor.name().hash(&mut hasher);
    (monitor.position().x, monitor.position().y).hash(&mut hasher);
    hasher.finish() as u32
}
