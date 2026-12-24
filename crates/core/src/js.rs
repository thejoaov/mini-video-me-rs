//! The few JavaScript rules the preferences file and the CSS strings depend on.

use serde_json::Value;

/// `Boolean(value)`
pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(it) => *it,
        Value::Number(it) => it.as_f64().is_some_and(|it| it != 0.0),
        Value::String(it) => !it.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `String(value)`, for the values people put in a preferences file.
pub fn string(value: &Value) -> String {
    match value {
        Value::String(it) => it.clone(),
        Value::Number(it) => number(it.as_f64().unwrap_or(f64::NAN)),
        Value::Object(_) => "[object Object]".into(),
        Value::Array(items) => items
            .iter()
            .map(|it| {
                if it.is_null() {
                    String::new()
                } else {
                    string(it)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        other => other.to_string(),
    }
}

/// A value shown in a menu, where a missing one is blank.
pub fn label(value: &Value) -> String {
    if value.is_null() {
        String::new()
    } else {
        string(value)
    }
}

/// `String(number)`: Rust and JavaScript agree on the digits, not on when to use an exponent.
pub fn number(value: f64) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if value == 0.0 {
        return "0".into();
    }

    let magnitude = value.abs();
    if (1e-6..1e21).contains(&magnitude) {
        return value.to_string();
    }

    let scientific = format!("{value:e}");
    if magnitude >= 1e21 {
        scientific.replace('e', "e+")
    } else {
        scientific
    }
}

/// `JSON.stringify(value, undefined, '\t')`
pub fn stringify(value: &Value) -> String {
    let mut out = String::new();
    write(value, 0, &mut out);
    out
}

fn write(value: &Value, depth: usize, out: &mut String) {
    let mut block = |open, close, lines: Vec<String>| {
        out.push(open);
        if !lines.is_empty() {
            let indent = "\t".repeat(depth + 1);
            out.push('\n');
            out.push_str(&indent);
            out.push_str(&lines.join(&format!(",\n{indent}")));
            out.push('\n');
            out.push_str(&"\t".repeat(depth));
        }
        out.push(close);
    };

    let nested = |value: &Value| {
        let mut line = String::new();
        write(value, depth + 1, &mut line);
        line
    };

    match value {
        Value::Array(items) => block('[', ']', items.iter().map(nested).collect()),
        Value::Object(entries) => block(
            '{',
            '}',
            entries
                .iter()
                .map(|(key, value)| format!("{}: {}", Value::from(key.as_str()), nested(value)))
                .collect(),
        ),
        Value::Number(it) => match it.as_f64() {
            Some(it) if it.is_finite() => out.push_str(&number(it)),
            _ => out.push_str("null"),
        },
        other => out.push_str(&other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numbers_print_like_javascript() {
        for (value, expected) in [
            (1.1, "1.1"),
            (1.1 + 0.1, "1.2000000000000002"),
            (1920.0, "1920"),
            (-0.0, "0"),
            (1e21, "1e+21"),
            (1.5e-7, "1.5e-7"),
            (0.000001, "0.000001"),
        ] {
            assert_eq!(number(value), expected);
        }
    }

    #[test]
    fn json_is_tab_indented() {
        assert_eq!(
            stringify(&json!({ "a": [1.0, {}], "b": [], "c": { "d": null } })),
            "{\n\t\"a\": [\n\t\t1,\n\t\t{}\n\t],\n\t\"b\": [],\n\t\"c\": {\n\t\t\"d\": null\n\t}\n}"
        );
    }
}
