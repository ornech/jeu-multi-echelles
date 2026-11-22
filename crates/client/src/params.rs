//! Parsing of `--param name=value` on the command line.

use serde_json::Value;

/// `name=value`: a value made only of digits is an entity identifier (number), anything else is
/// text. `None` if there is no `=` or the name is empty.
pub fn parse_param(arg: &str) -> Option<(String, Value)> {
    let (name, value) = arg.split_once('=')?;
    if name.is_empty() {
        return None;
    }
    let value = match value.parse::<u64>() {
        Ok(n) if value.bytes().all(|b| b.is_ascii_digit()) => Value::from(n),
        _ => Value::from(value),
    };
    Some((name.to_owned(), value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_are_an_entity_and_the_rest_is_text() {
        assert_eq!(
            parse_param("vessel=5"),
            Some(("vessel".into(), Value::from(5u64)))
        );
        assert_eq!(
            parse_param("base=B1"),
            Some(("base".into(), Value::from("B1")))
        );
        assert_eq!(
            parse_param("base=a=b"),
            Some(("base".into(), Value::from("a=b")))
        );
        assert_eq!(
            parse_param("base=+5"),
            Some(("base".into(), Value::from("+5")))
        );
    }

    #[test]
    fn a_param_without_name_or_equal_sign_is_refused() {
        assert_eq!(parse_param("=5"), None);
        assert_eq!(parse_param("vessel"), None);
    }
}
