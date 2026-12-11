use serde_json::Value;

/// Where `actual` fails to match `expected`, as readable lines; empty on a match.
///
/// An object matches when each key it lists matches, so unlisted keys are
/// ignored. A list must have the same length and match item by item. Anything
/// else must be equal.
pub fn mismatches(actual: &Value, expected: &Value, path: &str) -> Vec<String> {
    match (expected, actual) {
        (Value::Array(expected), Value::Array(actual)) => {
            let mut found = Vec::new();
            if actual.len() != expected.len() {
                found.push(format!(
                    "{path}: expected {} item(s), got {}: {}",
                    expected.len(),
                    actual.len(),
                    Value::Array(actual.clone())
                ));
            }
            for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
                found.extend(mismatches(actual, expected, &format!("{path}[{index}]")));
            }
            found
        }
        (Value::Object(expected), Value::Object(actual)) => expected
            .iter()
            .flat_map(|(key, expected)| {
                let at = format!("{path}.{key}");
                match actual.get(key) {
                    Some(actual) => mismatches(actual, expected, &at),
                    None => vec![format!("{at}: expected {expected}, got nothing")],
                }
            })
            .collect(),
        (Value::Array(_), _) => vec![format!("{path}: expected a list, got {actual}")],
        (Value::Object(_), _) => vec![format!("{path}: expected an object, got {actual}")],
        _ if actual == expected => Vec::new(),
        _ => vec![format!("{path}: expected {expected}, got {actual}")],
    }
}
