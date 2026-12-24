//! Shortcuts that work while the window is focused.

use crate::Platform;

/// Turns a shortcut from the preferences into the form [`pressed`] produces.
pub fn normalize(key: &str, platform: Platform) -> String {
    let (command, option) = match platform {
        Platform::Mac => ("meta", "option"),
        Platform::Other => ("control", "alt"),
    };

    key.to_lowercase()
        .replacen("commandorcontrol", command, 1)
        .replacen("optionoralt", option, 1)
}

/// The parts of a `keydown` event that shortcuts look at.
#[derive(Clone, Debug, Default)]
pub struct KeyPress {
    pub key: String,
    pub code: String,
    pub meta: bool,
    pub alt: bool,
    pub control: bool,
    pub shift: bool,
}

/// The shortcut a key press stands for, such as `meta+,` or `space`.
pub fn pressed(event: &KeyPress) -> String {
    let modifiers = [
        (event.meta, "meta"),
        (event.alt, "alt"),
        (event.control, "control"),
        (event.shift, "shift"),
    ];

    let mut keys: Vec<String> = modifiers
        .into_iter()
        .filter(|(held, _)| *held)
        .map(|(_, name)| name.to_owned())
        .collect();

    // Space, by its key, is blank: name it by its code instead.
    let is_blank = event.key.trim().is_empty();
    let name = if is_blank { &event.code } else { &event.key }.to_lowercase();

    if !name.is_empty() && !keys.contains(&name) {
        keys.push(name);
    }

    keys.join("+")
}
