//! What the page decides: which camera to open, how to show it, and what each key does.
//!
//! The original is a set of React hooks. A few of its habits come from React closures that
//! remember old values; they are kept on purpose, and each one is explained where it happens.

use std::collections::HashMap;

use serde_json::Value;

use crate::{
    Platform, VideoDevice,
    i18n::Languages,
    js,
    keyboard::{KeyPress, normalize, pressed},
    themes::Themes,
};

/// Why the list of cameras was requested.
#[derive(Clone, Debug, PartialEq)]
pub enum Lookup {
    /// To open a camera and show it.
    Open(Session),
    /// To switch to the next one.
    Next,
    /// To find the position of the one chosen in the tray menu.
    Position(String),
}

/// Why a camera was opened.
#[derive(Clone, Debug, PartialEq)]
pub enum Capture {
    Open(Session),
    Next,
    Chosen,
    /// Something was plugged in or out.
    DevicesChanged,
}

/// What the page has to do after an event, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// List the cameras, then call [`Renderer::on_cameras`].
    ListCameras(Lookup),
    /// Open a camera (any, without an id), then call [`Renderer::on_stream`] or
    /// [`Renderer::on_stream_error`].
    OpenCamera {
        id: Option<String>,
        reason: Capture,
    },
    /// Once the current effects are done, call [`Renderer::open`].
    Open(Session),
    /// Call [`Renderer::on_search_tick`] every second, from now on.
    StartSearching(Session),
    StopSearching,
    /// Call [`Renderer::on_not_found`] in three seconds.
    GiveUpLater(Session),
    SendActiveCamera(String),
    SendCameras(Vec<VideoDevice>),
    ToggleWindowSize,
    OpenPreferences,
    /// Call [`Renderer::on_mouse_idle`] in a second, unless this is asked again before that.
    HideCursorLater,
}

#[derive(Clone, Debug, PartialEq)]
enum Device {
    None,
    /// The search looked for a first camera and there was none. React tells this apart from
    /// `None`, so going from one to the other opens the camera again.
    Missing,
    Id(String),
}

impl Device {
    fn id(&self) -> Option<&String> {
        match self {
            // A webview hides camera ids until it is allowed to use them.
            Self::Id(id) if !id.is_empty() => Some(id),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Placement {
    x: f64,
    y: f64,
    zoom: f64,
    is_flipped: bool,
}

impl Placement {
    fn css(self) -> String {
        let [x, y, zoom] = [self.x, self.y, self.zoom].map(js::number);
        let flip = if self.is_flipped {
            "rotateY(180deg)"
        } else {
            ""
        };

        format!("translate({x}%, {y}%) scale({zoom}){flip}")
    }
}

/// The values an attempt to open a camera started with.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    device: Device,
    /// Whether a search had ever started. Only then can the attempt end in "not found".
    had_searched: bool,
    remembered: u32,
}

/// The placement given to a video that just appeared. The original takes it once, so a camera
/// that is plugged back in shows up where it first was, not where it was last left.
#[derive(Clone, Debug)]
struct Remembered {
    placement: Placement,
    /// Still the very object React holds as state, which the next adjustment edits in place.
    is_live: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Left,
    Right,
    Up,
    Down,
    NextCamera,
    ToggleWindowSize,
    ToggleShapes,
    Reset,
    ZoomIn,
    ZoomOut,
    Flip,
    OpenPreferences,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Loading,
    NotFound,
    Connected,
    Disconnected,
}

/// The page right now.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    /// Shown while there is no video.
    pub message: Option<String>,
    pub video: Option<VideoView>,
    /// CSS variables for the root element.
    pub variables: Vec<(&'static str, String)>,
    pub cursor: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VideoView {
    /// Changes when the video has to be a new element.
    pub element: u32,
    pub transform: String,
    /// Whether the border and the shape are on.
    pub is_framed: bool,
}

pub struct Renderer {
    themes: Themes,
    theme_overrides: Value,
    languages: Languages,
    language: String,
    theme: String,
    shapes: Vec<Value>,
    shape: usize,
    shortcuts: HashMap<String, Command>,
    /// Width, height and frame rate to ask the camera for.
    pub capture_size: (f64, f64, f64),

    status: Status,
    device: Device,
    placement: Placement,
    session: Session,
    remembered: Vec<Remembered>,
    is_first_open: bool,

    cameras: Vec<VideoDevice>,
    camera_index: i64,
    is_searching: bool,
    had_searched: bool,

    video: Option<VideoView>,
    elements: u32,
    variables: Vec<(&'static str, String)>,
    cursor: &'static str,
}

impl Renderer {
    /// `config` is the whole preferences file.
    pub fn new(config: &Value, platform: Platform) -> (Self, Vec<Effect>) {
        let number = |value: &Value| value.as_f64().unwrap_or_default();
        let camera = &config["camera"];

        let placement = Placement {
            x: number(&config["anchor"]["x"]),
            y: number(&config["anchor"]["y"]),
            zoom: config["zoom"].as_f64().unwrap_or(1.0),
            is_flipped: js::truthy(&config["flipHorizontal"]),
        };
        let session = Session {
            device: Device::None,
            had_searched: false,
            remembered: 0,
        };

        let mut this = Self {
            themes: Themes::new(Some(&config["customThemes"])),
            theme_overrides: config["themeOverrides"].clone(),
            languages: Languages::new(Some(&config["customLanguages"])),
            language: name_or_default(&config["language"]),
            theme: name_or_default(&config["theme"]),
            shapes: config["shapes"].as_array().cloned().unwrap_or_default(),
            shape: 0,
            shortcuts: shortcuts(&config["shortcuts"], platform),
            capture_size: (
                number(&camera["width"]),
                number(&camera["height"]),
                number(&camera["frameRate"]),
            ),
            status: Status::Loading,
            device: Device::None,
            placement,
            session: session.clone(),
            remembered: vec![Remembered {
                placement,
                is_live: true,
            }],
            is_first_open: true,
            cameras: Vec::new(),
            camera_index: 0,
            is_searching: false,
            had_searched: false,
            video: None,
            elements: 0,
            variables: Vec::new(),
            cursor: "",
        };

        this.apply_theme();
        this.apply_shape();

        (this, vec![Effect::Open(session)])
    }

    pub fn view(&self) -> View {
        let message = self.video.is_none().then(|| {
            let key = match self.status {
                Status::Loading => "loading",
                Status::NotFound => "notFound",
                Status::Connected => "connected",
                Status::Disconnected => "disconnected",
            };
            format!("{}...", self.languages.term(key, &self.language))
        });

        View {
            message,
            video: self.video.clone(),
            variables: self.variables.clone(),
            cursor: self.cursor,
        }
    }

    /// Starts an attempt to open a camera.
    pub fn open(&mut self, session: Session) -> Vec<Effect> {
        vec![Effect::ListCameras(Lookup::Open(session))]
    }

    pub fn on_cameras(&mut self, cameras: Vec<VideoDevice>, reason: Lookup) -> Vec<Effect> {
        match reason {
            Lookup::Open(session) => {
                self.cameras = cameras;

                let id = session.device.id().cloned();
                let mut effects = vec![Effect::OpenCamera {
                    id: id.clone(),
                    reason: Capture::Open(session.clone()),
                }];
                effects.extend(id.map(Effect::SendActiveCamera));
                effects.push(Effect::SendCameras(self.cameras.clone()));

                self.frame_video(&session);
                effects
            }

            Lookup::Next => {
                let last = i64::try_from(cameras.len()).unwrap_or(i64::MAX) - 1;
                self.camera_index = if self.camera_index == last {
                    0
                } else {
                    self.camera_index + 1
                };

                let next = usize::try_from(self.camera_index).ok();
                let Some(camera) = next.and_then(|at| cameras.get(at)) else {
                    return Vec::new();
                };

                vec![
                    Effect::SendActiveCamera(camera.id.clone()),
                    Effect::OpenCamera {
                        id: Some(camera.id.clone()),
                        reason: Capture::Next,
                    },
                ]
            }

            Lookup::Position(id) => {
                let index = cameras.iter().position(|it| it.id == id);
                self.camera_index = index.and_then(|at| i64::try_from(at).ok()).unwrap_or(0);
                Vec::new()
            }
        }
    }

    /// A camera opened. Says whether there is a video to show it in; if not, it can be closed.
    pub fn on_stream(&mut self, reason: Capture) -> (bool, Vec<Effect>) {
        let has_video = self.video.is_some();

        let effects = match reason {
            Capture::Open(_) if has_video => {
                self.set_status(Status::Connected);
                Vec::new()
            }
            // The first attempt always ends here: it is what asks for permission. The search that
            // follows finds the id of the camera and opens it for real.
            Capture::Open(session) => self.search_again(session),
            _ => Vec::new(),
        };

        (has_video, effects)
    }

    /// A camera did not open. `is_not_found` when that is because there is none.
    pub fn on_stream_error(&mut self, reason: Capture, is_not_found: bool) -> Vec<Effect> {
        match reason {
            Capture::Open(session) => self.search_again(session),
            Capture::DevicesChanged if is_not_found => {
                let mut effects = self.set_device(Device::None);
                effects.extend(self.set_searching(true));
                self.set_status(Status::Disconnected);
                effects
            }
            _ => Vec::new(),
        }
    }

    fn search_again(&mut self, session: Session) -> Vec<Effect> {
        let mut effects = self.set_searching(true);
        effects.extend(self.set_device(Device::None));
        effects.push(Effect::GiveUpLater(session));
        effects
    }

    pub fn on_not_found(&mut self, session: &Session) {
        if session.had_searched {
            self.set_status(Status::NotFound);
        }
    }

    pub fn on_search_tick(&mut self, session: Session) -> Vec<Effect> {
        let first = self.cameras.first().map(|it| it.id.clone());
        let mut effects = self.open(session);

        if first.as_ref().is_some_and(|id| !id.is_empty()) {
            effects.extend(self.set_searching(false));
        }
        effects.extend(self.set_device(first.map_or(Device::Missing, Device::Id)));

        effects
    }

    /// Something was plugged in or out. The original goes back to the default camera here.
    pub fn on_devices_changed(&mut self) -> Vec<Effect> {
        vec![Effect::OpenCamera {
            id: None,
            reason: Capture::DevicesChanged,
        }]
    }

    /// A camera was chosen in the tray menu.
    pub fn use_camera(&mut self, id: String) -> Vec<Effect> {
        vec![
            Effect::OpenCamera {
                id: Some(id.clone()),
                reason: Capture::Chosen,
            },
            Effect::ListCameras(Lookup::Position(id)),
        ]
    }

    /// The tray menu wants the list of cameras. The active one is not sent along: that would
    /// update the menu, which would ask for the list again.
    pub fn send_cameras(&self) -> Vec<Effect> {
        vec![Effect::SendCameras(self.cameras.clone())]
    }

    pub fn set_language(&mut self, id: &Value) {
        self.language = name_or_default(id);
    }

    pub fn set_theme(&mut self, id: &Value) {
        let id = name_or_default(id);
        if self.theme != id {
            self.theme = id;
            self.apply_theme();
            self.after_render();
        }
    }

    fn apply_theme(&mut self) {
        for (name, value) in self
            .themes
            .css_variables(&self.theme, &self.theme_overrides)
        {
            self.set_variable(name, value);
        }
    }

    pub fn on_double_click(&self) -> Vec<Effect> {
        vec![Effect::ToggleWindowSize]
    }

    pub fn on_mouse_move(&mut self) -> Vec<Effect> {
        self.cursor = "default";
        vec![Effect::HideCursorLater]
    }

    pub fn on_mouse_idle(&mut self) {
        self.cursor = "none";
    }

    /// `None` when the key is not a shortcut.
    pub fn on_key(&mut self, event: &KeyPress) -> Option<Vec<Effect>> {
        let command = *self.shortcuts.get(&pressed(event))?;

        match command {
            Command::Left => self.adjust(|it| it.x -= 1.0),
            Command::Right => self.adjust(|it| it.x += 1.0),
            Command::Up => self.adjust(|it| it.y -= 1.0),
            Command::Down => self.adjust(|it| it.y += 1.0),
            Command::ZoomIn => self.adjust(|it| it.zoom += 0.1),
            Command::ZoomOut => self.adjust(|it| it.zoom -= 0.1),
            Command::Flip => self.flip(),
            Command::Reset => {
                self.detach_remembered();
                self.place(Placement {
                    zoom: 1.0,
                    ..self.placement
                });
            }
            Command::ToggleShapes => {
                self.shape = if self.shape + 1 < self.shapes.len() {
                    self.shape + 1
                } else {
                    0
                };
                self.apply_shape();
            }
            Command::NextCamera => return Some(vec![Effect::ListCameras(Lookup::Next)]),
            Command::ToggleWindowSize => return Some(vec![Effect::ToggleWindowSize]),
            Command::OpenPreferences => return Some(vec![Effect::OpenPreferences]),
        }

        Some(Vec::new())
    }

    fn adjust(&mut self, change: impl Fn(&mut Placement)) {
        let mut placement = self.placement;
        change(&mut placement);

        for it in self.remembered.iter_mut().filter(|it| it.is_live) {
            it.placement = Placement {
                is_flipped: it.placement.is_flipped,
                ..placement
            };
        }
        self.detach_remembered();
        self.place(placement);
    }

    fn flip(&mut self) {
        self.place(Placement {
            is_flipped: !self.placement.is_flipped,
            ..self.placement
        });
    }

    fn detach_remembered(&mut self) {
        for it in &mut self.remembered {
            it.is_live = false;
        }
    }

    fn place(&mut self, placement: Placement) {
        if placement == self.placement {
            return;
        }
        self.placement = placement;
        self.after_render();

        if let Some(video) = &mut self.video {
            video.transform = placement.css();
        }
    }

    /// Dresses up the video at the start of an attempt.
    fn frame_video(&mut self, session: &Session) {
        let remembered = self.remembered.get(session.remembered as usize);

        if let (Some(video), Some(remembered)) = (&mut self.video, remembered) {
            video.transform = remembered.placement.css();
            video.is_framed = true;
        }

        // This is why the image starts mirrored when `flipHorizontal` is off.
        if self.is_first_open {
            self.flip();
            self.is_first_open = false;
        }
    }

    /// The first time something changes after the first attempt, the placement is remembered.
    fn after_render(&mut self) {
        if !self.is_first_open && self.remembered.len() == 1 {
            self.remembered.push(Remembered {
                placement: self.placement,
                is_live: true,
            });
        }
    }

    fn set_status(&mut self, status: Status) {
        if self.status != status {
            self.status = status;
            self.after_render();
        }
    }

    fn set_device(&mut self, device: Device) -> Vec<Effect> {
        if self.device == device {
            return Vec::new();
        }
        self.device = device;
        self.after_render();

        match (self.device.id(), &self.video) {
            (Some(_), None) => {
                self.elements += 1;
                self.video = Some(VideoView {
                    element: self.elements,
                    transform: String::new(),
                    is_framed: false,
                });
            }
            (None, Some(_)) => self.video = None,
            _ => {}
        }

        self.session = Session {
            device: self.device.clone(),
            had_searched: self.had_searched,
            remembered: u32::from(self.remembered.len() > 1),
        };
        vec![Effect::Open(self.session.clone())]
    }

    fn set_searching(&mut self, searching: bool) -> Vec<Effect> {
        if self.is_searching == searching {
            return Vec::new();
        }
        self.is_searching = searching;
        self.after_render();

        if !searching {
            return vec![Effect::StopSearching];
        }
        // With a camera already chosen the original never starts looking, so one that was busy
        // when it was opened stays "not found" until the app restarts.
        if self.device.id().is_some() {
            return Vec::new();
        }
        self.had_searched = true;
        vec![Effect::StartSearching(self.session.clone())]
    }

    fn set_variable(&mut self, name: &'static str, value: String) {
        match self.variables.iter_mut().find(|(it, _)| *it == name) {
            Some((_, current)) => *current = value,
            None => self.variables.push((name, value)),
        }
    }

    fn apply_shape(&mut self) {
        if let Some(shape) = self.shapes.get(self.shape) {
            self.set_variable("--clip-path", js::string(shape));
        }
    }
}

fn name_or_default(id: &Value) -> String {
    id.as_str()
        .filter(|it| !it.is_empty())
        .unwrap_or("default")
        .to_owned()
}

/// `config` is the `shortcuts` preference. When two share a key, the last one here wins.
fn shortcuts(config: &Value, platform: Platform) -> HashMap<String, Command> {
    let offset = &config["adjustCameraOffset"];
    let zoom = &config["zoom"];

    [
        (&offset["left"], Command::Left),
        (&offset["right"], Command::Right),
        (&offset["up"], Command::Up),
        (&offset["down"], Command::Down),
        (&config["toggleCam"], Command::NextCamera),
        (&config["toggleWindowSize"], Command::ToggleWindowSize),
        (&config["toggleShapes"], Command::ToggleShapes),
        (&config["reset"], Command::Reset),
        (&zoom["in"], Command::ZoomIn),
        (&zoom["out"], Command::ZoomOut),
        (&config["flipHorizontal"], Command::Flip),
        (&config["openPreferencesFile"], Command::OpenPreferences),
    ]
    .into_iter()
    .map(|(key, command)| (normalize(&js::string(key), platform), command))
    .collect()
}
