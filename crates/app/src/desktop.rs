//! The real desktop behind [`Host`].

use std::{collections::HashMap, path::Path, thread, time::Duration};

use mini_video_me_core::{
    Action, Bounds, Host, Item, Kind, Shortcut, TITLE, ToRenderer, WindowOptions, displays::Display,
};
use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent, Wry,
    image::Image,
    menu::{
        CheckMenuItemBuilder, IconMenuItemBuilder, IsMenuItem, Menu, MenuItemBuilder,
        PredefinedMenuItem, Submenu, SubmenuBuilder,
    },
    tray::{TrayIcon, TrayIconBuilder},
    webview::{PermissionKind, PermissionResponse},
};
#[cfg(not(target_os = "macos"))]
use tauri::{LogicalPosition, LogicalSize};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_opener::OpenerExt;

use crate::{
    accelerator,
    events::{Event, send},
};

pub const WINDOW: &str = "main";

pub struct Desktop {
    app: AppHandle,
    icon: Image<'static>,
    tray: TrayIcon,
    window: Option<WebviewWindow>,
}

/// What each menu item does, by its id. The tray's click handler reads it.
#[derive(Default)]
struct Actions(std::sync::Mutex<HashMap<String, Action>>);

impl Desktop {
    pub fn new(app: &AppHandle) -> tauri::Result<Self> {
        let icon = Image::from_bytes(include_bytes!("../icons/tray.png"))?;
        app.manage(Actions::default());

        let tray = TrayIconBuilder::with_id("tray")
            .icon(icon.clone())
            .icon_as_template(true)
            .tooltip(TITLE)
            .show_menu_on_left_click(true)
            .on_menu_event(|app, event| {
                let actions = app.state::<Actions>();
                let action = actions
                    .0
                    .lock()
                    .ok()
                    .and_then(|it| it.get(event.id().as_ref()).cloned());
                if let Some(action) = action {
                    send(app, Event::Menu(action));
                }
            })
            .build(app)?;

        Ok(Self {
            app: app.clone(),
            icon,
            tray,
            window: None,
        })
    }

    fn try_create_window(&mut self, options: WindowOptions) -> tauri::Result<()> {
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

    fn try_set_menu(&self, items: &[Item]) -> tauri::Result<()> {
        let mut builder = MenuBuilder {
            desktop: self,
            actions: HashMap::new(),
        };
        let menu = Menu::new(&self.app)?;
        for item in items {
            menu.append(&*builder.build(item)?)?;
        }

        if let Ok(mut actions) = self.app.state::<Actions>().0.lock() {
            *actions = builder.actions;
        }
        self.tray.set_menu(Some(menu))
    }
}

struct MenuBuilder<'a> {
    desktop: &'a Desktop,
    actions: HashMap<String, Action>,
}

impl MenuBuilder<'_> {
    fn id_for(&mut self, action: &Action) -> String {
        let id = format!("tray-{}", self.actions.len());
        self.actions.insert(id.clone(), action.clone());
        id
    }

    fn submenu(
        &mut self,
        label: &str,
        items: &[Item],
        enabled: bool,
    ) -> tauri::Result<Submenu<Wry>> {
        let submenu = SubmenuBuilder::new(&self.desktop.app, label)
            .enabled(enabled)
            .build()?;
        for item in items {
            submenu.append(&*self.build(item)?)?;
        }
        Ok(submenu)
    }

    fn build(&mut self, item: &Item) -> tauri::Result<Box<dyn IsMenuItem<Wry>>> {
        let app = &self.desktop.app;
        // In a label `&` marks the key that picks the item; doubled, it is just an ampersand.
        let label = item.label.replace('&', "&&");

        Ok(match &item.kind {
            Kind::Title => Box::new(
                IconMenuItemBuilder::new(label)
                    .icon(self.desktop.icon.clone())
                    .enabled(false)
                    .build(app)?,
            ),
            Kind::Separator => Box::new(PredefinedMenuItem::separator(app)?),
            Kind::Button {
                action,
                accelerator,
            } => {
                let id = self.id_for(action);
                let accelerator = match action {
                    // What Electron gives to its `quit` role.
                    Action::Quit if !cfg!(windows) => Some("CommandOrControl+Q"),
                    _ => accelerator.as_deref(),
                };
                // Keys Tauri can't read cost the hint, not the item.
                let with_keys = accelerator.and_then(|keys| {
                    MenuItemBuilder::with_id(&id, &label)
                        .accelerator(accelerator::from_electron(keys))
                        .build(app)
                        .ok()
                });
                Box::new(match with_keys {
                    Some(item) => item,
                    None => MenuItemBuilder::with_id(&id, &label).build(app)?,
                })
            }
            Kind::Choice { action, is_current } => Box::new(
                CheckMenuItemBuilder::with_id(self.id_for(action), label)
                    .checked(*is_current)
                    .enabled(!is_current)
                    .build(app)?,
            ),
            Kind::Submenu { items, enabled } => Box::new(self.submenu(&label, items, *enabled)?),
        })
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
        report(self.try_set_menu(&items));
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

    fn open_file(&mut self, path: &Path) {
        if let Err(error) = self
            .app
            .opener()
            .open_path(path.to_string_lossy(), None::<&str>)
        {
            eprintln!("{}: {error}", path.display());
        }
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
