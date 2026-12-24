//! What the app does outside of the page.

use serde_json::Value;

use crate::{
    Bounds, Movement, Platform, ScreenModule, VideoDevice,
    displays::{Display, Profile, parse_system_profiler},
    i18n::Languages,
    menu::{self, Action, Item},
    store::{Result, Store},
    themes::Themes,
};

/// Messages for the page.
#[derive(Clone, Debug, PartialEq)]
pub enum ToRenderer {
    /// Asks for the list of cameras.
    ListCameras,
    UseCamera(String),
    SetTheme(Value),
    SetLanguage(Value),
}

/// Shortcuts that work while other apps are focused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortcut {
    Move(Movement),
    ToggleSize,
    ToggleVisibility,
}

/// The preferences that shape the window when it is created.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowOptions {
    pub has_shadow: bool,
    pub width: f64,
    pub height: f64,
}

/// The desktop, as seen by [`MainProcess`]. Coordinates are in logical pixels.
pub trait Host {
    /// Monitors, the primary one first.
    fn displays(&self) -> Vec<Display>;
    /// The output of `system_profiler -json SPDisplaysDataType`. Asked once, on macOS only.
    fn system_profiler(&self) -> String;

    fn create_window(&mut self, options: WindowOptions);
    fn bounds(&self) -> Bounds;
    /// Moves and resizes the window, animated on macOS.
    fn set_bounds(&mut self, bounds: Bounds);
    fn set_position(&mut self, x: f64, y: f64);
    fn set_maximum_size(&mut self, width: f64, height: f64);
    fn set_visible(&mut self, visible: bool);
    fn send(&mut self, message: ToRenderer);

    fn set_menu(&mut self, items: Vec<Item>);
    /// `accelerator` is in Electron's notation.
    fn register_shortcut(&mut self, accelerator: &str, shortcut: Shortcut);
    fn open_file(&mut self, path: &std::path::Path);
    /// Asks a yes or no question. A yes comes back through [`MainProcess::confirm_reset`].
    fn ask_to_reset(&mut self, question: &str, yes: &str, no: &str);
    /// Calls [`MainProcess::resume_watching`] in a second.
    fn resume_watching_later(&mut self);
    fn restart(&mut self);
    fn quit(&mut self);
}

pub struct MainProcess<H> {
    host: H,
    platform: Platform,
    store: Store,
    languages: Languages,
    themes: Themes,
    preferences_accelerator: Option<String>,
    profiles: Option<Vec<Profile>>,
    screen: ScreenModule,
    cameras: Vec<VideoDevice>,
    active_camera: String,
    /// Off while the app itself is the one changing the preferences.
    restarts_on_change: bool,
}

impl<H: Host> MainProcess<H> {
    pub fn launch(mut host: H, store: Store, platform: Platform) -> Result<Self> {
        // The original reads these while its modules load, before new defaults are merged in.
        let languages = Languages::new(Some(&store.get("customLanguages")?));
        let themes = Themes::new(Some(&store.get("customThemes")?));
        let preferences_accelerator = store.get("shortcuts")?["openPreferencesFile"]
            .as_str()
            .map(str::to_owned);

        store.merge_new_defaults()?;

        let sizes = store.get("screen")?;
        host.create_window(WindowOptions {
            has_shadow: store.get("hasShadow")?.as_bool().unwrap_or(true),
            width: sizes["initial"]["width"].as_f64().unwrap_or_default(),
            height: sizes["initial"]["height"].as_f64().unwrap_or_default(),
        });

        let mut this = Self {
            screen: ScreenModule::new(&mut host, &sizes),
            host,
            platform,
            store,
            languages,
            themes,
            preferences_accelerator,
            profiles: None,
            cameras: Vec::new(),
            active_camera: String::new(),
            restarts_on_change: true,
        };

        this.show_menu()?;
        this.screen.move_to_edge(&mut this.host, this.screen.edge());
        this.register_shortcuts()?;

        Ok(this)
    }

    /// Starts over with the preferences as they are in the file now, leaving the window where it
    /// was. The original can only restart the whole app.
    pub fn relaunch(self) -> Result<Self> {
        let (display, edge, size) = (
            self.screen.display(),
            self.screen.edge(),
            self.screen.size(),
        );

        let mut this = Self::launch(self.host, self.store, self.platform)?;
        this.on_menu(Action::MoveToDisplay(display))?;
        this.on_menu(Action::SetSize(size))?;
        // Every one of these also keeps the app from restarting because of its own change.
        this.on_menu(Action::MoveToEdge(edge))?;
        Ok(this)
    }

    pub fn host(&mut self) -> &mut H {
        &mut self.host
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn register_shortcuts(&mut self) -> Result<()> {
        let shortcuts = self.store.get("shortcuts")?;
        let movement = &shortcuts["moveCamera"];

        for (accelerator, shortcut) in [
            (&movement["up"], Shortcut::Move(Movement::Up)),
            (&movement["down"], Shortcut::Move(Movement::Down)),
            (&movement["left"], Shortcut::Move(Movement::Left)),
            (&movement["right"], Shortcut::Move(Movement::Right)),
            (&shortcuts["resizeCamera"]["toggle"], Shortcut::ToggleSize),
            (&shortcuts["hideCamera"], Shortcut::ToggleVisibility),
        ] {
            if let Some(accelerator) = accelerator.as_str() {
                self.host.register_shortcut(accelerator, shortcut);
            }
        }

        Ok(())
    }

    fn show_menu(&mut self) -> Result<()> {
        if self.profiles.is_none() {
            self.profiles = Some(match self.platform {
                Platform::Mac => parse_system_profiler(&self.host.system_profiler()),
                Platform::Other => Vec::new(),
            });
        }

        let items = menu::build(&menu::Context {
            languages: &self.languages,
            themes: &self.themes,
            current_language: self.store.get("language")?,
            current_theme: self.store.get("theme")?,
            preferences_accelerator: self.preferences_accelerator.clone(),
            screen: &self.screen,
            displays: self.host.displays(),
            profiles: self.profiles.as_deref().unwrap_or_default(),
            cameras: &self.cameras,
            active_camera: &self.active_camera,
        });
        self.host.set_menu(items);

        Ok(())
    }

    fn update_menu(&mut self) -> Result<()> {
        self.show_menu()?;
        self.host.send(ToRenderer::ListCameras);
        Ok(())
    }

    pub fn on_shortcut(&mut self, shortcut: Shortcut) -> Result<()> {
        match shortcut {
            Shortcut::Move(movement) => {
                self.screen.move_by(&mut self.host, movement);
                self.update_menu()
            }
            // The original leaves the size checked in the menu as it was here.
            Shortcut::ToggleSize => {
                self.screen.toggle_size(&mut self.host);
                Ok(())
            }
            Shortcut::ToggleVisibility => {
                self.screen.toggle_visibility(&mut self.host);
                Ok(())
            }
        }
    }

    pub fn on_menu(&mut self, action: Action) -> Result<()> {
        match action {
            Action::OpenPreferences => {
                self.open_preferences();
                return Ok(());
            }
            Action::ResetPreferences => {
                let language = self.store.get("language")?;
                let language = language.as_str().unwrap_or("default");
                let term = |key| self.languages.term(key, language);
                let (question, yes, no) =
                    (term("resetSettingsConfirmation"), term("yes"), term("no"));
                self.host.ask_to_reset(&question, &yes, &no);
                return Ok(());
            }
            Action::Quit => {
                self.host.quit();
                return Ok(());
            }
            _ => self.restarts_on_change = false,
        }

        match action {
            Action::SetLanguage(id) => {
                self.store.set("language", id.clone())?;
                self.host.send(ToRenderer::SetLanguage(id));
            }
            Action::SetTheme(id) => {
                self.store.set("theme", id.clone())?;
                self.host.send(ToRenderer::SetTheme(id));
            }
            Action::SetSize(size) => self.screen.set_size(&mut self.host, size),
            Action::MoveToEdge(edge) => self.screen.move_to_edge(&mut self.host, edge),
            Action::MoveToDisplay(id) => self.screen.move_to_display(&mut self.host, id),
            Action::UseCamera(id) => {
                self.active_camera.clone_from(&id);
                self.host.send(ToRenderer::UseCamera(id));
            }
            Action::OpenPreferences | Action::ResetPreferences | Action::Quit => {}
        }

        self.host.resume_watching_later();
        self.update_menu()
    }

    pub fn open_preferences(&mut self) {
        self.host.open_file(self.store.path());
    }

    /// The person said yes to [`Host::ask_to_reset`]. The app restarts when it sees the new file.
    pub fn confirm_reset(&mut self) -> Result<()> {
        self.store.reset()
    }

    /// The page asked for the other size.
    pub fn on_toggle_size(&mut self) -> Result<()> {
        self.screen.toggle_size(&mut self.host);
        self.update_menu()
    }

    /// The page listed the cameras.
    pub fn on_cameras(&mut self, cameras: Vec<VideoDevice>) -> Result<()> {
        if cameras.is_empty() {
            return Ok(());
        }
        self.cameras = cameras;
        self.show_menu()
    }

    /// The page switched to another camera.
    pub fn on_active_camera(&mut self, id: String) -> Result<()> {
        if id.is_empty() {
            return Ok(());
        }
        self.active_camera = id;
        self.update_menu()
    }

    pub fn on_window_moved(&mut self) -> Result<()> {
        if self.screen.follow_window(&mut self.host) {
            self.update_menu()?;
        }
        Ok(())
    }

    pub fn on_store_file_changed(&mut self) {
        if self.restarts_on_change {
            self.host.restart();
        }
    }

    pub fn resume_watching(&mut self) {
        self.restarts_on_change = true;
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, json};

    use super::*;
    use crate::{Edge, Size};

    #[derive(Default)]
    struct FakeHost {
        window: Bounds,
        shortcuts: Vec<String>,
        restarts: usize,
    }

    impl Host for FakeHost {
        fn displays(&self) -> Vec<Display> {
            [(1, 0.0), (2, 1000.0)]
                .map(|(id, x)| {
                    let area = Bounds {
                        x,
                        y: 0.0,
                        width: 1000.0,
                        height: 800.0,
                    };
                    Display {
                        id,
                        name: None,
                        bounds: area,
                        work_area: area,
                    }
                })
                .into()
        }
        fn system_profiler(&self) -> String {
            String::new()
        }
        fn create_window(&mut self, options: WindowOptions) {
            self.shortcuts.clear();
            self.window = Bounds {
                x: 0.0,
                y: 0.0,
                width: options.width,
                height: options.height,
            };
        }
        fn bounds(&self) -> Bounds {
            self.window
        }
        fn set_bounds(&mut self, bounds: Bounds) {
            self.window = bounds;
        }
        fn set_position(&mut self, x: f64, y: f64) {
            (self.window.x, self.window.y) = (x, y);
        }
        fn register_shortcut(&mut self, accelerator: &str, _: Shortcut) {
            self.shortcuts.push(accelerator.to_owned());
        }
        fn restart(&mut self) {
            self.restarts += 1;
        }
        fn set_maximum_size(&mut self, _: f64, _: f64) {}
        fn set_visible(&mut self, _: bool) {}
        fn send(&mut self, _: ToRenderer) {}
        fn set_menu(&mut self, _: Vec<Item>) {}
        fn open_file(&mut self, _: &std::path::Path) {}
        fn ask_to_reset(&mut self, _: &str, _: &str, _: &str) {}
        fn resume_watching_later(&mut self) {}
        fn quit(&mut self) {}
    }

    #[test]
    fn a_relaunch_applies_the_settings_and_keeps_the_place() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(folder.path().join("config.json"), Platform::Mac).unwrap();
        let mut process =
            MainProcess::launch(FakeHost::default(), store.clone(), Platform::Mac).unwrap();
        process.on_menu(Action::MoveToDisplay(2)).unwrap();
        process.on_menu(Action::SetSize(Size::Large)).unwrap();
        process.on_menu(Action::MoveToEdge(Edge::TopLeft)).unwrap();
        let before = process.host.window;

        let changes = [
            ("/screen/large/width".to_owned(), json!(500)),
            ("/shortcuts/hideCamera".to_owned(), json!("Alt+H")),
        ];
        store.update(Map::from_iter(changes)).unwrap();
        let mut process = process.relaunch().unwrap();

        let after = process.host.window;
        assert_eq!((after.x, after.y), (before.x, before.y));
        assert_eq!((after.width, after.height), (500.0, 600.0));
        assert_eq!(process.host.shortcuts.len(), 6);
        assert!(process.host.shortcuts.contains(&"Alt+H".to_owned()));

        // The change came from the app itself. Later ones, from an editor, restart it.
        process.on_store_file_changed();
        assert_eq!(process.host.restarts, 0);
        process.resume_watching();
        process.on_store_file_changed();
        assert_eq!(process.host.restarts, 1);
    }
}
