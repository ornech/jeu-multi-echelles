//! Reader of the `.po` catalogues, with the French one (`locale/fr.po`) embedded at build
//! time (A12). Shared by the tools that display text (`specs/noyau/outil-observation.md`).

use std::collections::HashMap;

/// Why a `.po` text is refused.
#[derive(Debug, PartialEq, Eq)]
pub enum PoError {
    /// The same `msgid` appears twice: the catalogue would silently keep one of them.
    DuplicateMsgid(String),
}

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
    /// and the empty msgid (header) is ignored. An empty `msgstr` is an absent translation; a
    /// repeated `msgid` is an error.
    pub fn parse(po: &str) -> Result<Catalog, PoError> {
        enum Slot {
            None,
            Id,
            Str,
        }
        let mut entries = HashMap::new();
        let mut seen = std::collections::HashSet::new();
        let (mut id, mut text, mut slot) = (String::new(), String::new(), Slot::None);
        let mut duplicate = None;
        let mut flush = |id: &mut String, text: &mut String| {
            if !id.is_empty() {
                let (id, text) = (std::mem::take(id), std::mem::take(text));
                if !seen.insert(id.clone()) {
                    duplicate.get_or_insert(id.clone());
                }
                if !text.is_empty() {
                    entries.insert(id, text);
                }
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
        match duplicate {
            Some(id) => Err(PoError::DuplicateMsgid(id)),
            None => Ok(Catalog { entries }),
        }
    }

    /// The embedded French catalogue, or why it is refused.
    pub fn try_french() -> Result<Catalog, PoError> {
        Catalog::parse(include_str!("../../../locale/fr.po"))
    }

    /// The embedded French catalogue; a refused one is a build defect, so this panics.
    pub fn french() -> Catalog {
        Catalog::try_french().expect("locale/fr.po is a valid catalogue")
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
    // Exactly one quote on each side: a string may end with an escaped quote.
    let quoted = quoted.trim();
    let inner = quoted.strip_prefix('"').unwrap_or(quoted);
    let inner = inner.strip_suffix('"').unwrap_or(inner);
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
        let c = Catalog::parse(PO).unwrap();
        assert_eq!(c.get("a.b"), Some("Bonjour {name}, \"ok\"."));
        assert_eq!(c.get(""), None);
    }

    #[test]
    fn parameters_are_substituted() {
        let c = Catalog::parse(PO).unwrap();
        let r = c.render("a.b", &[("name", "Aube".to_owned())]);
        assert_eq!(r.text, "Bonjour Aube, \"ok\".");
        assert!(r.missing.is_empty());
    }

    #[test]
    fn an_identifier_without_translation_is_shown_as_it_is_and_reported() {
        let r = Catalog::parse(PO).unwrap().render("x.y", &[]);
        assert_eq!(r.text, "x.y");
        assert_eq!(r.missing, vec!["x.y".to_owned()]);
    }

    fn one(po: &str, id: &str) -> Option<String> {
        Catalog::parse(po).unwrap().get(id).map(str::to_owned)
    }

    #[test]
    fn a_string_ending_with_an_escaped_quote_keeps_it() {
        let po = "msgid \"a\"\nmsgstr \"Dit \\\"x\\\"\"\n";
        assert_eq!(one(po, "a").as_deref(), Some("Dit \"x\""));
    }

    #[test]
    fn backslashes_are_unescaped_one_level_only() {
        let po = "msgid \"a\"\nmsgstr \"C:\\\\dir\\\\\"\nmsgid \"b\"\nmsgstr \"\\\\n\"\n";
        assert_eq!(one(po, "a").as_deref(), Some("C:\\dir\\"));
        assert_eq!(one(po, "b").as_deref(), Some("\\n"));
    }

    #[test]
    fn a_msgstr_on_several_lines_is_concatenated() {
        let po = "msgid \"a\"\nmsgstr \"\"\n\"Premier \"\n\"second.\"\n";
        assert_eq!(one(po, "a").as_deref(), Some("Premier second."));
    }

    #[test]
    fn a_msgid_on_several_lines_is_concatenated() {
        let po = "msgid \"\"\n\"a.\"\n\"b\"\nmsgstr \"ok\"\n";
        assert_eq!(one(po, "a.b").as_deref(), Some("ok"));
    }

    #[test]
    fn comments_are_ignored_even_when_they_look_like_entries() {
        let po = "# msgid \"x\"\n#. note\n#: file.rs:1\n#, fuzzy\n# \"stray\"\nmsgid \"a\"\n# in between\nmsgstr \"ok\"\n";
        let c = Catalog::parse(po).unwrap();
        assert_eq!(c.get("a"), Some("ok"));
        assert_eq!(c.get("x"), None);
    }

    #[test]
    fn an_empty_msgstr_is_an_absent_translation() {
        let po = "msgid \"a\"\nmsgstr \"\"\n\nmsgid \"b\"\nmsgstr \"ok\"\n";
        let c = Catalog::parse(po).unwrap();
        assert_eq!(c.get("a"), None);
        let r = c.render("a", &[]);
        assert_eq!(
            (r.text.as_str(), r.missing.as_slice()),
            ("a", &["a".to_owned()][..])
        );
        assert_eq!(c.get("b"), Some("ok"));
    }

    #[test]
    fn a_duplicate_msgid_is_refused() {
        let po = "msgid \"a\"\nmsgstr \"un\"\n\nmsgid \"a\"\nmsgstr \"deux\"\n";
        assert_eq!(
            Catalog::parse(po).err(),
            Some(PoError::DuplicateMsgid("a".to_owned()))
        );
    }

    #[test]
    fn a_duplicate_msgid_is_refused_even_when_the_first_msgstr_is_empty() {
        let po = "msgid \"a\"\nmsgstr \"\"\n\nmsgid \"a\"\nmsgstr \"deux\"\n";
        assert!(Catalog::parse(po).is_err());
    }

    #[test]
    fn the_shipped_catalogue_has_no_duplicate() {
        assert!(Catalog::try_french().is_ok());
    }
}
