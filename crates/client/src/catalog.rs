//! French catalogue (`locale/fr.po`), embedded at build time (A12).

use std::collections::HashMap;

pub struct Catalog {
    entries: HashMap<String, String>,
}

/// A displayable text, and the identifiers that had no translation (shown as they are).
#[derive(Debug, PartialEq, Eq)]
pub struct Rendered {
    pub text: String,
    pub missing: Vec<String>,
}

impl Catalog {
    /// Reads `msgid` / `msgstr` pairs (strings on one or several lines); `#` lines are comments
    /// and the empty msgid (header) is ignored.
    pub fn parse(po: &str) -> Catalog {
        enum Slot {
            None,
            Id,
            Str,
        }
        let mut entries = HashMap::new();
        let (mut id, mut text, mut slot) = (String::new(), String::new(), Slot::None);
        let mut flush = |id: &mut String, text: &mut String| {
            if !id.is_empty() {
                entries.insert(std::mem::take(id), std::mem::take(text));
            }
            id.clear();
            text.clear();
        };
        for line in po.lines().map(str::trim) {
            if let Some(rest) = line.strip_prefix("msgid ") {
                flush(&mut id, &mut text);
                id = unquote(rest);
                slot = Slot::Id;
            } else if let Some(rest) = line.strip_prefix("msgstr ") {
                text = unquote(rest);
                slot = Slot::Str;
            } else if line.starts_with('"') {
                match slot {
                    Slot::Id => id.push_str(&unquote(line)),
                    Slot::Str => text.push_str(&unquote(line)),
                    Slot::None => {}
                }
            }
        }
        flush(&mut id, &mut text);
        Catalog { entries }
    }

    pub fn french() -> Catalog {
        Catalog::parse(include_str!("../../../locale/fr.po"))
    }

    pub fn get(&self, id: &str) -> Option<&str> {
        self.entries.get(id).map(String::as_str)
    }

    /// Translates `id`, replacing each `{name}` by its parameter. Without translation the
    /// identifier itself is returned and reported in `missing`.
    pub fn render(&self, id: &str, params: &[(&str, String)]) -> Rendered {
        match self.get(id) {
            Some(template) => {
                let mut text = template.to_owned();
                for (name, value) in params {
                    text = text.replace(&format!("{{{name}}}"), value);
                }
                Rendered {
                    text,
                    missing: vec![],
                }
            }
            None => Rendered {
                text: id.to_owned(),
                missing: vec![id.to_owned()],
            },
        }
    }
}

/// Content of a quoted `.po` string, with `\"`, `\\`, `\n` and `\t` unescaped.
fn unquote(quoted: &str) -> String {
    let inner = quoted.trim().trim_start_matches('"').trim_end_matches('"');
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PO: &str = "msgid \"\"\nmsgstr \"\"\n\"Language: fr\\n\"\n\nmsgid \"a.b\"\nmsgstr \"Bonjour {name}, \\\"ok\\\".\"\n";

    #[test]
    fn a_translation_is_found_and_the_header_is_skipped() {
        let c = Catalog::parse(PO);
        assert_eq!(c.get("a.b"), Some("Bonjour {name}, \"ok\"."));
        assert_eq!(c.get(""), None);
    }

    #[test]
    fn parameters_are_substituted() {
        let c = Catalog::parse(PO);
        let r = c.render("a.b", &[("name", "Aube".to_owned())]);
        assert_eq!(r.text, "Bonjour Aube, \"ok\".");
        assert!(r.missing.is_empty());
    }

    #[test]
    fn an_identifier_without_translation_is_shown_as_it_is_and_reported() {
        let r = Catalog::parse(PO).render("x.y", &[]);
        assert_eq!(r.text, "x.y");
        assert_eq!(r.missing, vec!["x.y".to_owned()]);
    }
}
