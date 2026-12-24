//! Themes: the built-in ones and those people add to their preferences.

use serde_json::{Value, json};

use crate::js;

fn theme(
    id: &str,
    display_name: &str,
    text_color: Option<&str>,
    border_color: &str,
    border_width: &str,
) -> Value {
    json!({
        "id": id,
        "displayName": display_name,
        "textColor": text_color,
        "borderColor": border_color,
        "borderWidth": border_width,
    })
}

fn built_in() -> Vec<Value> {
    vec![
        theme(
            "aura",
            "Aura",
            None,
            "linear-gradient(to bottom right, #a277ff, #61ffca)",
            "5px",
        ),
        theme("borderless", "Borderless", None, "#18191c", "0"),
        theme(
            "default",
            "Default",
            Some("#fff"),
            "linear-gradient(to right, #988BC7, #FF79C6)",
            "5px",
        ),
        theme(
            "dusk",
            "Dusk",
            None,
            "linear-gradient(43deg, #4158D0 0%, #C850C0 46%, #FFCC70 100%)",
            "5px",
        ),
        theme(
            "launchbase",
            "Launchbase",
            None,
            "linear-gradient(to bottom right, #FD951F, #8c7ae6)",
            "5px",
        ),
        theme(
            "lemon",
            "Lemon",
            None,
            "linear-gradient(45deg, #85FFBD 0%, #FFFB7D 100%)",
            "5px",
        ),
        theme(
            "omni",
            "Omni",
            None,
            "linear-gradient(to bottom right, #67E480, #FF79C6)",
            "5px",
        ),
        theme(
            "rainbown",
            "Rainbown",
            None,
            "linear-gradient(90deg, rgba(255,0,0,1) 0%, rgba(255,154,0,1) 10%, rgba(208,222,33,1) 20%, rgba(79,220,74,1) 30%, rgba(63,218,216,1) 40%, rgba(47,201,226,1) 50%, rgba(28,127,238,1) 60%, rgba(95,21,242,1) 70%, rgba(186,12,248,1) 80%, rgba(251,7,217,1) 90%, rgba(255,0,0,1) 100%)",
            "5px",
        ),
        theme(
            "scarlet",
            "Scarlet",
            None,
            "linear-gradient(to bottom right, #dd2919, #771d16)",
            "5px",
        ),
        theme(
            "turquoise",
            "Turquoise",
            None,
            "linear-gradient(to bottom right, #42d3ff, #2f86a1)",
            "5px",
        ),
        theme(
            "vivid",
            "Vivid",
            None,
            "linear-gradient(90deg, #00DBDE 0%, #FC00FF 100%)",
            "5px",
        ),
        theme("yellow", "Yellow", Some("#18191c"), "#f6db04", "5px"),
    ]
}

/// Every theme available, in menu order.
#[derive(Clone, Debug)]
pub struct Themes(Vec<Value>);

impl Themes {
    /// `custom` is the `customThemes` preference.
    pub fn new(custom: Option<&Value>) -> Self {
        let custom = custom
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .cloned();

        Self(built_in().into_iter().chain(custom).collect())
    }

    /// The id and display name of each theme.
    pub fn iter(&self) -> impl Iterator<Item = (&Value, String)> {
        self.0
            .iter()
            .map(|it| (&it["id"], js::label(&it["displayName"])))
    }

    /// The CSS variables a theme sets, with `overrides` (the `themeOverrides` preference) on top.
    /// What a theme leaves out is not listed, so the previous theme's value stays.
    pub fn css_variables(&self, id: &str, overrides: &Value) -> Vec<(&'static str, String)> {
        let find = |id: &str| self.0.iter().find(|it| it["id"] == id);
        let Some(theme) = find(id).or_else(|| find("default")) else {
            return Vec::new();
        };

        [
            ("--border-color", "borderColor"),
            ("--border-width", "borderWidth"),
            ("--text-color", "textColor"),
        ]
        .into_iter()
        .filter_map(|(variable, key)| {
            [&overrides[key], &theme[key]]
                .into_iter()
                .find(|value| js::truthy(value))
                .map(|value| (variable, js::string(value)))
        })
        .collect()
    }
}
