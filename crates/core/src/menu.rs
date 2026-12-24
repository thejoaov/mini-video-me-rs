//! The tray menu, as data.

use serde_json::Value;

use crate::{
    Edge, ScreenModule, Size, TITLE, VERSION, VideoDevice,
    displays::{Display, Profile, describe},
    i18n::Languages,
    themes::Themes,
};

/// What a click on a menu item does.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    OpenPreferences,
    ResetPreferences,
    SetLanguage(Value),
    SetTheme(Value),
    SetSize(Size),
    MoveToEdge(Edge),
    MoveToDisplay(u32),
    UseCamera(String),
    Quit,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// The app's name and version, next to its icon.
    Title,
    Separator,
    Button {
        action: Action,
        /// In Electron's notation, as written in the preferences.
        accelerator: Option<String>,
    },
    /// One of several options. The current one is checked, and can't be clicked.
    Choice {
        action: Action,
        is_current: bool,
    },
    Submenu {
        items: Vec<Item>,
        enabled: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub label: String,
    pub kind: Kind,
}

impl Item {
    fn button(label: String, action: Action, accelerator: Option<String>) -> Self {
        Self {
            label,
            kind: Kind::Button {
                action,
                accelerator,
            },
        }
    }

    fn choice(label: String, action: Action, is_current: bool) -> Self {
        Self {
            label,
            kind: Kind::Choice { action, is_current },
        }
    }

    fn submenu(label: String, items: Vec<Self>) -> Self {
        Self {
            label,
            kind: Kind::Submenu {
                items,
                enabled: true,
            },
        }
    }

    fn separator() -> Self {
        Self {
            label: String::new(),
            kind: Kind::Separator,
        }
    }
}

/// Everything the menu shows.
pub(crate) struct Context<'a> {
    pub languages: &'a Languages,
    pub themes: &'a Themes,
    pub current_language: Value,
    pub current_theme: Value,
    pub preferences_accelerator: Option<String>,
    pub screen: &'a ScreenModule,
    pub displays: Vec<Display>,
    pub profiles: &'a [Profile],
    pub cameras: &'a [VideoDevice],
    pub active_camera: &'a str,
}

pub(crate) fn build(context: &Context) -> Vec<Item> {
    let language = context.current_language.as_str().unwrap_or("default");
    let term = |key: &str| context.languages.term(key, language);

    let languages = context.languages.iter().map(|(id, name)| {
        let is_current = *id == context.current_language;
        Item::choice(name, Action::SetLanguage(id.clone()), is_current)
    });

    let themes = context.themes.iter().map(|(id, name)| {
        let label = if id == "default" {
            term(&name.to_lowercase())
        } else {
            name
        };
        let is_current = *id == context.current_theme;
        Item::choice(label, Action::SetTheme(id.clone()), is_current)
    });

    let sizes = [(Size::Initial, "small"), (Size::Large, "large")].map(|(size, key)| {
        Item::choice(
            term(key),
            Action::SetSize(size),
            context.screen.size() == size,
        )
    });

    let edges = [
        (Edge::TopLeft, "topLeft"),
        (Edge::TopRight, "topRight"),
        (Edge::BottomRight, "bottomRight"),
        (Edge::BottomLeft, "bottomLeft"),
    ]
    .map(|(edge, key)| {
        Item::choice(
            term(key),
            Action::MoveToEdge(edge),
            context.screen.edge() == edge,
        )
    });

    let displays = context.displays.iter().map(|display| {
        let label = format!(
            "{} {}",
            term("display"),
            describe(display, context.profiles)
        );
        let is_current = context.screen.display() == display.id;
        Item::choice(label, Action::MoveToDisplay(display.id), is_current)
    });

    let cameras = context.cameras.iter().map(|camera| {
        let is_current = context.active_camera == camera.id;
        Item::choice(
            camera.label.clone(),
            Action::UseCamera(camera.id.clone()),
            is_current,
        )
    });

    vec![
        Item {
            label: format!("{TITLE} v{VERSION}"),
            kind: Kind::Title,
        },
        Item::button(
            term("settings"),
            Action::OpenPreferences,
            context.preferences_accelerator.clone(),
        ),
        Item::button(term("resetSettings"), Action::ResetPreferences, None),
        Item::separator(),
        Item::submenu(term("language"), languages.collect()),
        Item::submenu(term("themes"), themes.collect()),
        Item::separator(),
        Item::submenu(term("windowSize"), sizes.into()),
        Item::submenu(term("screenEdge"), edges.into()),
        Item::submenu(term("displays"), displays.collect()),
        Item {
            label: term("videoInputSource"),
            kind: Kind::Submenu {
                items: cameras.collect(),
                enabled: !context.cameras.is_empty(),
            },
        },
        Item::separator(),
        Item::button(term("close"), Action::Quit, None),
    ]
}
