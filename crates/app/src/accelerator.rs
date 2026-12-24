//! Electron's notation for shortcuts, which the preferences use, in the one Tauri reads.

/// `Shift+Alt+CommandOrControl+Up` stays as it is; `Meta+Plus` becomes `Super+Equal`.
pub fn from_electron(accelerator: &str) -> String {
    // A lone or trailing `+` is the key itself.
    let accelerator = match accelerator.strip_suffix('+') {
        Some(rest) => format!("{rest}Plus"),
        None => accelerator.to_owned(),
    };

    let mut keys: Vec<String> = Vec::new();
    let mut modifiers: Vec<String> = Vec::new();

    for part in accelerator.split('+').map(str::trim) {
        let lower = part.to_lowercase();
        match lower.as_str() {
            "command" | "cmd" | "super" | "meta" => modifiers.push("Super".into()),
            "commandorcontrol" | "cmdorctrl" => modifiers.push("CmdOrCtrl".into()),
            "control" | "ctrl" => modifiers.push("Control".into()),
            "alt" | "option" | "altgr" => modifiers.push("Alt".into()),
            "shift" => modifiers.push("Shift".into()),
            "plus" => keys.push("Equal".into()),
            "return" => keys.push("Enter".into()),
            "esc" => keys.push("Escape".into()),
            "numdec" => keys.push("NumpadDecimal".into()),
            "numadd" => keys.push("NumpadAdd".into()),
            "numsub" => keys.push("NumpadSubtract".into()),
            "nummult" => keys.push("NumpadMultiply".into()),
            "numdiv" => keys.push("NumpadDivide".into()),
            _ => match lower.strip_prefix("num").filter(|it| it.len() == 1) {
                Some(digit) => keys.push(format!("Numpad{digit}")),
                None => keys.push(part.to_owned()),
            },
        }
    }

    // Electron takes the parts in any order; Tauri wants the key last.
    modifiers.extend(keys);
    modifiers.join("+")
}

#[cfg(test)]
mod tests {
    use mini_video_me_core::{
        Platform,
        keyboard::{KeyPress, record_global},
        store::defaults,
    };
    use serde_json::Value;
    use tauri_plugin_global_shortcut::Shortcut;

    use super::from_electron;

    fn parse(accelerator: &str) -> Shortcut {
        let converted = from_electron(accelerator);
        converted
            .parse()
            .unwrap_or_else(|error| panic!("{accelerator} -> {converted}: {error}"))
    }

    #[test]
    fn reads_the_default_shortcuts() {
        fn collect(value: &Value, found: &mut Vec<String>) {
            match value {
                Value::String(it) => found.push(it.clone()),
                Value::Object(it) => it.values().for_each(|it| collect(it, found)),
                _ => {}
            }
        }

        for platform in [Platform::Mac, Platform::Other] {
            let shortcuts = &defaults(platform)["shortcuts"];
            let mut found = vec![
                shortcuts["openPreferencesFile"]
                    .as_str()
                    .unwrap()
                    .to_owned(),
            ];
            for key in ["moveCamera", "resizeCamera", "hideCamera"] {
                collect(&shortcuts[key], &mut found);
            }
            assert_eq!(found.len(), 7);
            found.iter().for_each(|it| {
                parse(it);
            });
        }
    }

    #[test]
    fn reads_every_shortcut_the_settings_record() {
        let named = "ArrowUp ArrowDown ArrowLeft ArrowRight Equal Minus Comma Period Slash Backslash \
            Semicolon Quote BracketLeft BracketRight Backquote NumpadAdd NumpadSubtract \
            NumpadMultiply NumpadDivide NumpadDecimal Numpad0 Numpad9 Space Enter Backspace Delete \
            Insert Home End PageUp PageDown KeyA KeyZ Digit0 Digit9 F1 F12 F24";

        for code in named.split_whitespace() {
            let event = KeyPress {
                code: code.into(),
                alt: true,
                control: true,
                ..KeyPress::default()
            };
            for platform in [Platform::Mac, Platform::Other] {
                let recorded = record_global(&event, platform);
                parse(&recorded.unwrap_or_else(|| panic!("{code} was not recorded")));
            }
        }
    }

    #[test]
    fn reads_what_only_electron_calls_that_way() {
        assert_eq!(parse("Meta+A"), parse("Super+A"));
        assert_eq!(parse("F5+Shift"), parse("Shift+F5"));
        assert_eq!(parse("Option+num7"), parse("Alt+Numpad7"));
        assert_eq!(parse("Control++"), parse("Ctrl+="));
        assert_eq!(parse("Control+Return"), parse("Ctrl+Enter"));
        parse("PageUp");
        parse("Shift+Alt+Delete");
    }
}
