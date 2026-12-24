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

/// What to save for a key press recorded as a shortcut that works in the window.
pub fn record(event: &KeyPress, platform: Platform) -> Option<String> {
    if is_modifier(&event.key) {
        return None;
    }
    let keys = pressed(event);
    let command = match platform {
        Platform::Mac => "meta+",
        Platform::Other => "control+",
    };
    Some(keys.replacen(command, "CommandOrControl+", 1))
}

/// What to save for one that works everywhere, in Electron's notation. Those need a modifier, or
/// the key would stop working in other apps.
pub fn record_global(event: &KeyPress, platform: Platform) -> Option<String> {
    let key = electron_key(&event.code)?;
    let (meta, control) = match platform {
        Platform::Mac => ("CommandOrControl", "Control"),
        Platform::Other => ("Super", "CommandOrControl"),
    };

    let mut keys: Vec<&str> = [
        (event.shift, "Shift"),
        (event.alt, "Alt"),
        (event.control, control),
        (event.meta, meta),
    ]
    .into_iter()
    .filter_map(|(held, name)| held.then_some(name))
    .collect();

    let is_function_key = key.len() > 1 && key.starts_with('F');
    let has_modifier = event.alt || event.control || event.meta;
    if !has_modifier && !is_function_key {
        return None;
    }
    keys.push(&key);
    Some(keys.join("+"))
}

fn is_modifier(key: &str) -> bool {
    matches!(
        key,
        "Shift" | "Alt" | "AltGraph" | "Control" | "Meta" | "CapsLock" | "Fn" | "Dead"
    )
}

/// Names a key by where it is, so that Shift and Option don't change it.
fn electron_key(code: &str) -> Option<String> {
    let is_single = |it: &str| it.chars().count() == 1;
    if let Some(key) = ["Key", "Digit"]
        .iter()
        .find_map(|it| code.strip_prefix(it))
        .filter(|it| is_single(it))
    {
        return Some(key.to_owned());
    }
    if let Some(digit) = code.strip_prefix("Numpad").filter(|it| is_single(it)) {
        return Some(format!("num{digit}"));
    }
    if let Some(number) = code.strip_prefix('F')
        && number.parse().is_ok_and(|it: u8| (1..=24).contains(&it))
    {
        return Some(code.to_owned());
    }

    let key = match code {
        "ArrowUp" => "Up",
        "ArrowDown" => "Down",
        "ArrowLeft" => "Left",
        "ArrowRight" => "Right",
        "Equal" => "=",
        "Minus" => "-",
        "Comma" => ",",
        "Period" => ".",
        "Slash" => "/",
        "Backslash" => "\\",
        "Semicolon" => ";",
        "Quote" => "'",
        "BracketLeft" => "[",
        "BracketRight" => "]",
        "Backquote" => "`",
        "NumpadAdd" => "numadd",
        "NumpadSubtract" => "numsub",
        "NumpadMultiply" => "nummult",
        "NumpadDivide" => "numdiv",
        "NumpadDecimal" => "numdec",
        "Space" | "Enter" | "Backspace" | "Delete" | "Insert" | "Home" | "End" | "PageUp"
        | "PageDown" => code,
        _ => return None,
    };
    Some(key.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(key: &str, code: &str, modifiers: &str) -> KeyPress {
        KeyPress {
            key: key.into(),
            code: code.into(),
            meta: modifiers.contains('m'),
            alt: modifiers.contains('a'),
            control: modifiers.contains('c'),
            shift: modifiers.contains('s'),
        }
    }

    #[test]
    fn a_recorded_shortcut_is_the_one_pressed_later() {
        for platform in [Platform::Mac, Platform::Other] {
            for event in [
                press("o", "KeyO", ""),
                press(" ", "Space", ""),
                press("ArrowLeft", "ArrowLeft", "s"),
                press("+", "Equal", "s"),
                press(",", "Comma", "m"),
                press(",", "Comma", "c"),
                press("K", "KeyK", "mcas"),
            ] {
                let saved = record(&event, platform).unwrap();
                assert_eq!(normalize(&saved, platform), pressed(&event), "{saved}");
            }
        }
    }

    #[test]
    fn modifiers_alone_are_not_a_shortcut() {
        assert_eq!(
            record(&press("Shift", "ShiftLeft", "s"), Platform::Mac),
            None
        );
        assert_eq!(
            record_global(&press("Shift", "ShiftLeft", "s"), Platform::Mac),
            None
        );
    }

    #[test]
    fn global_shortcuts_need_a_modifier() {
        let record = |event| record_global(&event, Platform::Mac);

        assert_eq!(record(press("O", "KeyO", "s")), None);
        assert_eq!(record(press("F5", "F5", "")).as_deref(), Some("F5"));
        assert_eq!(
            record(press("ArrowUp", "ArrowUp", "msa")).as_deref(),
            Some("Shift+Alt+CommandOrControl+Up")
        );
    }
}
