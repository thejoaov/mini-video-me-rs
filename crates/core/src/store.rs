//! `config.json`: the same file, defaults, validation and upgrade rules as the original.

use std::{
    fmt, fs, io,
    path::{Path, PathBuf},
};

use serde_json::{Map, Value, json};

use crate::{Platform, js};

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    /// The file is valid JSON, but something in it has the wrong type.
    Schema(Vec<String>),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Schema(problems) => write!(f, "Config schema violation: {}", problems.join("; ")),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// The preferences of a fresh install.
pub fn defaults(platform: Platform) -> Map<String, Value> {
    let global = |key: &str| match platform {
        Platform::Mac => format!("Shift+Alt+CommandOrControl+{key}"),
        Platform::Other => format!("Shift+Alt+{key}"),
    };

    let defaults = json!({
        "language": "default",
        "theme": "default",
        "customLanguages": [{
            "id": "custom",
            "displayName": "Custom",
            "dictionary": {
                "default": "Default",
                "language": "Language",
                "topLeft": "Top left",
                "topRight": "Top right",
                "bottomLeft": "Bottom left",
                "bottomRight": "Bottom right",
                "small": "Small",
                "large": "Large",
                "settings": "Settings",
                "themes": "Themes",
                "windowSize": "Window Size",
                "screenEdge": "Screen Edge",
                "display": "Display",
                "videoInputSource": "Video Input Source",
                "close": "Close",
                "loading": "Camera loading",
                "connected": "Camera connected",
                "disconnected": "Camera disconnected",
                "notFound": "Camera not found",
            },
        }],
        "customThemes": [{
            "id": "custom",
            "displayName": "Custom",
            "textColor": "#fff",
            "borderColor": "linear-gradient(to right, #988BC7, #FF79C6)",
            "borderWidth": "5px",
        }],
        "themeOverrides": { "textColor": null, "borderWidth": null },
        "hasShadow": true,
        "camera": { "width": 1920, "height": 1080, "frameRate": 60 },
        "anchor": { "x": 0, "y": 0 },
        "shortcuts": {
            "moveCamera": {
                "up": global("Up"),
                "down": global("Down"),
                "left": global("Left"),
                "right": global("Right"),
            },
            "resizeCamera": { "toggle": global("1") },
            "hideCamera": global("2"),
            "openPreferencesFile": "CommandOrControl+,",
            "adjustCameraOffset": {
                "left": "ArrowLeft",
                "right": "ArrowRight",
                "up": "ArrowUp",
                "down": "ArrowDown",
            },
            "flipHorizontal": "/",
            "toggleCam": "Backspace",
            "toggleWindowSize": "Space",
            "toggleShapes": "o",
            "reset": "r",
            "zoom": { "in": "=", "out": "-" },
        },
        "shapes": ["circle(50% at 50% 50%)", "polygon(0 0, 100% 0, 100% 100%, 0% 100%)"],
        "screen": {
            "initial": { "width": 300, "height": 300 },
            "large": { "width": 600, "height": 600 },
        },
        "zoom": 1.1,
        "flipHorizontal": false,
    });

    match defaults {
        Value::Object(it) => it,
        _ => Map::new(),
    }
}

/// The types the original's schema asks for, by path. `*` stands for every item of an array.
const SCHEMA: &[(&str, &str)] = &[
    ("language", "string"),
    ("theme", "string"),
    ("customLanguages", "array"),
    ("customLanguages/*", "object"),
    ("customThemes", "array"),
    ("customThemes/*", "object"),
    ("themeOverrides", "object"),
    ("hasShadow", "boolean"),
    ("camera", "object"),
    ("camera/width", "number"),
    ("camera/height", "number"),
    ("camera/frameRate", "number"),
    ("anchor", "object"),
    ("anchor/x", "number"),
    ("anchor/y", "number"),
    ("shortcuts", "object"),
    ("shortcuts/moveCamera", "object"),
    ("shortcuts/moveCamera/up", "string"),
    ("shortcuts/moveCamera/down", "string"),
    ("shortcuts/moveCamera/left", "string"),
    ("shortcuts/moveCamera/right", "string"),
    ("shortcuts/resizeCamera", "object"),
    ("shortcuts/resizeCamera/initial", "string"),
    ("shortcuts/resizeCamera/large", "string"),
    ("shortcuts/hideCamera", "string"),
    ("screen", "object"),
    ("screen/initial", "object"),
    ("screen/initial/width", "number"),
    ("screen/initial/height", "number"),
    ("screen/large", "object"),
    ("screen/large/width", "number"),
    ("screen/large/height", "number"),
    ("shapes", "array"),
    ("shapes/*", "string"),
    ("flipHorizontal", "boolean"),
    ("zoom", "number"),
];

fn type_of(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn validate(value: &Value) -> Result<()> {
    let mut problems = Vec::new();

    if !value.is_object() {
        problems.push("`` must be object".to_owned());
    }

    for (path, expected) in SCHEMA {
        let (path, each_item) = match path.strip_suffix("/*") {
            Some(path) => (path, true),
            None => (*path, false),
        };
        let Some(found) = value.pointer(&format!("/{path}")) else {
            continue;
        };

        let found: Vec<(String, &Value)> = if each_item {
            let items = found.as_array().into_iter().flatten().enumerate();
            items.map(|(at, it)| (format!("{path}/{at}"), it)).collect()
        } else {
            vec![(path.to_owned(), found)]
        };

        for (path, value) in found {
            if type_of(value) != *expected {
                problems.push(format!("`{path}` must be {expected}"));
            }
        }
    }

    if problems.is_empty() {
        Ok(())
    } else {
        Err(Error::Schema(problems))
    }
}

/// `lodash.merge(target, source)`: objects and arrays merge entry by entry, the rest is replaced.
fn merge(target: &mut Value, source: &Value) {
    match (target, source) {
        (Value::Object(target), Value::Object(source)) => merge_objects(target, source),
        (Value::Array(target), Value::Array(source)) => {
            for (at, value) in source.iter().enumerate() {
                match target.get_mut(at) {
                    Some(slot) => merge(slot, value),
                    None => target.push(value.clone()),
                }
            }
        }
        (target, source) => *target = source.clone(),
    }
}

fn merge_objects(target: &mut Map<String, Value>, source: &Map<String, Value>) {
    for (key, value) in source {
        match target.get_mut(key) {
            Some(slot) => merge(slot, value),
            None => {
                target.insert(key.clone(), value.clone());
            }
        }
    }
}

/// Sets a value the way electron-store does, where a dot in a key means "inside of".
fn set_path(store: &mut Map<String, Value>, path: &str, value: Value) {
    let mut keys: Vec<String> = Vec::new();
    let mut joins_previous = false;

    for part in path.split('.') {
        match keys.last_mut() {
            Some(last) if joins_previous => {
                last.pop();
                last.push('.');
                last.push_str(part);
            }
            _ => keys.push(part.to_owned()),
        }
        joins_previous = part.ends_with('\\');
    }

    if keys
        .iter()
        .any(|it| matches!(it.as_str(), "__proto__" | "prototype" | "constructor"))
    {
        return;
    }

    let Some(last) = keys.pop() else { return };
    let mut object = store;

    for key in keys {
        let slot = object.entry(key).or_insert_with(|| json!({}));
        if !slot.is_object() {
            *slot = json!({});
        }
        let Value::Object(inner) = slot else { return };
        object = inner;
    }

    object.insert(last, value);
}

/// The preferences file. Like the original, it is read again on every access.
#[derive(Clone, Debug)]
pub struct Store {
    path: PathBuf,
    platform: Platform,
}

impl Store {
    /// Opens the preferences, creating the file when it is missing or is not JSON.
    pub fn open(path: impl Into<PathBuf>, platform: Platform) -> Result<Self> {
        let store = Self {
            path: path.into(),
            platform,
        };

        let saved = store.read()?;
        let mut complete = defaults(platform);
        let is_complete = complete.keys().all(|key| saved.contains_key(key));
        complete.extend(saved);

        if !is_complete {
            store.write(complete)?;
        }

        Ok(store)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Everything in the file. A missing or malformed file reads as empty.
    pub fn read(&self) -> Result<Map<String, Value>> {
        let text = match fs::read(&self.path) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Map::new()),
            Err(error) => return Err(error.into()),
        };
        let Ok(value) = serde_json::from_str::<Value>(&text) else {
            return Ok(Map::new());
        };

        validate(&value)?;

        match value {
            Value::Object(it) => Ok(it),
            _ => Ok(Map::new()),
        }
    }

    pub fn get(&self, key: &str) -> Result<Value> {
        Ok(self.read()?.remove(key).unwrap_or_default())
    }

    pub fn set(&self, key: &str, value: Value) -> Result<()> {
        self.set_all([(key.to_owned(), value)])
    }

    fn set_all(&self, entries: impl IntoIterator<Item = (String, Value)>) -> Result<()> {
        let mut store = self.read()?;
        for (key, value) in entries {
            set_path(&mut store, &key, value);
        }
        self.write(store)
    }

    /// Changes only the given values. Each key is a path in the file: `/screen/large/width`.
    pub fn update(&self, changes: Map<String, Value>) -> Result<()> {
        let mut store = Value::Object(self.read()?);

        for (path, value) in changes {
            let mut slot = &mut store;
            for key in path.split('/').skip(1) {
                if !slot.is_object() {
                    *slot = json!({});
                }
                slot = &mut slot[key];
            }
            *slot = value;
        }

        match store {
            Value::Object(store) => self.write(store),
            _ => Ok(()),
        }
    }

    pub fn reset(&self) -> Result<()> {
        self.set_all(defaults(self.platform))
    }

    /// Adds the preferences that newer versions brought to a file saved by an older one.
    pub fn merge_new_defaults(&self) -> Result<()> {
        let mut updated = defaults(self.platform);
        merge_objects(&mut updated, &self.read()?);
        self.set_all(updated)
    }

    /// Replaces the file in one step, so nobody reads it half written.
    fn write(&self, store: Map<String, Value>) -> Result<()> {
        let store = Value::Object(store);
        validate(&store)?;

        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }

        // Follows links, so a config.json kept in a dotfiles folder stays a link.
        let target = fs::canonicalize(&self.path).unwrap_or_else(|_| self.path.clone());
        let temporary = target.with_extension("json.tmp");

        fs::write(&temporary, js::stringify(&store))?;
        if let Ok(metadata) = fs::metadata(&target) {
            fs::set_permissions(&temporary, metadata.permissions())?;
        }
        fs::rename(&temporary, &target)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store_with(text: &str) -> (tempfile::TempDir, Result<Store>) {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("nested/config.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        (folder, Store::open(path, Platform::Mac))
    }

    #[test]
    fn a_missing_file_is_created_with_the_defaults() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(folder.path().join("a/b/config.json"), Platform::Mac).unwrap();

        assert_eq!(store.read().unwrap(), defaults(Platform::Mac));
    }

    #[test]
    fn preferences_survive_an_upgrade() {
        let (_folder, store) =
            store_with(r#"{ "theme": "dusk", "screen": { "initial": { "width": 200 } } }"#);
        let store = store.unwrap();
        store.merge_new_defaults().unwrap();

        assert_eq!(store.get("theme").unwrap(), "dusk");
        assert_eq!(
            store.get("screen").unwrap()["initial"],
            json!({ "width": 200, "height": 300 })
        );
        assert_eq!(store.get("zoom").unwrap(), 1.1);
    }

    #[test]
    fn an_update_leaves_the_rest_alone() {
        let (_folder, store) =
            store_with(r#"{ "mine": 1, "screen": { "large": { "width": 9 } } }"#);
        let store = store.unwrap();
        let change =
            |path: &str, value: Value| store.update(Map::from_iter([(path.into(), value)]));

        change("/screen/large/height", json!(700)).unwrap();
        change("/themeOverrides/borderWidth", json!("0")).unwrap();
        assert!(change("/zoom", json!("big")).is_err());

        let saved = store.read().unwrap();
        assert_eq!(saved["mine"], 1);
        assert_eq!(
            saved["screen"],
            json!({ "large": { "width": 9, "height": 700 } })
        );
        assert_eq!(saved["themeOverrides"]["borderWidth"], "0");
        assert_eq!(saved["zoom"], 1.1);
    }

    #[test]
    fn a_wrong_type_names_the_preference() {
        let (_folder, store) = store_with(r#"{ "zoom": "big", "shapes": [1] }"#);

        assert_eq!(
            store.unwrap_err().to_string(),
            "Config schema violation: `shapes/0` must be string; `zoom` must be number"
        );
    }
}
