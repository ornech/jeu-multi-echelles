//! Views and refusals as French text (A12). Nothing here is a game rule: the server's answer is
//! turned into sentences by the catalogue, and an identifier without translation is reported.

use po_catalog::{Catalog, Rendered};
use protocol::message::{Author, Content, Entry, Outcome, ServerMessage, ViewContent};
use serde_json::Value;

/// An entity parameter `{"id", "name"}` shows its name (world data, not translated); a text
/// stays text.
fn param(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Object(o) => match o.get("name") {
            Some(Value::String(name)) => name.clone(),
            _ => value.to_string(),
        },
        other => other.to_string(),
    }
}

fn params_of(value: &Value) -> Vec<(String, String)> {
    value
        .as_object()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), param(v))).collect())
        .unwrap_or_default()
}

fn borrowed(params: &[(String, String)]) -> Vec<(&str, String)> {
    params
        .iter()
        .map(|(k, v)| (k.as_str(), v.clone()))
        .collect()
}

/// Joins sub-renderings: the text of the outer one, the missing identifiers of all.
fn with(catalog: &Catalog, id: &str, params: &[(&str, Rendered)]) -> Rendered {
    let mut missing = vec![];
    let plain: Vec<(&str, String)> = params
        .iter()
        .map(|(name, r)| {
            missing.extend(r.missing.iter().cloned());
            (*name, r.text.clone())
        })
        .collect();
    let mut outer = catalog.render(id, &plain);
    missing.extend(outer.missing);
    outer.missing = missing;
    outer
}

fn literal(text: String) -> Rendered {
    Rendered {
        text,
        missing: vec![],
    }
}

fn entry(catalog: &Catalog, e: &Entry) -> Rendered {
    let author = match &e.author {
        Author::Character(c) => {
            catalog.render("view.logbook.author.character", &[("name", c.name.clone())])
        }
        Author::Robot(_) => catalog.render("view.logbook.author.robot", &[]),
    };
    let text = match &e.content {
        Content::Claim(c) => {
            let params = params_of(&c.claim.params);
            catalog.render(&format!("fact.{}", c.claim.kind), &borrowed(&params))
        }
        Content::Message(m) => {
            let params = params_of(&m.params);
            catalog.render(&m.message_id, &borrowed(&params))
        }
    };
    with(
        catalog,
        "view.logbook.entry",
        &[
            ("index", literal(e.index.to_string())),
            ("category", literal(e.category.clone())),
            ("tick", literal(e.tick.to_string())),
            ("author", author),
            ("text", text),
        ],
    )
}

/// The text of a server answer. A reason is always translated; if it cannot be, it is listed in
/// `missing` (the caller treats that as an error), never silently displayed.
pub fn render(catalog: &Catalog, message: &ServerMessage) -> Rendered {
    match message {
        // Drawn by the radar of the client, never written as text: nothing to render.
        ServerMessage::Radar { .. }
        | ServerMessage::Aboard { .. }
        | ServerMessage::Sky { .. }
        | ServerMessage::Pilot { .. } => Rendered {
            text: String::new(),
            missing: Vec::new(),
        },
        ServerMessage::Refusal { reason, .. } => with(
            catalog,
            "refusal",
            &[("reason", catalog.render(reason, &[]))],
        ),
        ServerMessage::IntentResult {
            outcome: Outcome::Accepted,
            ..
        } => catalog.render("intent.accepted", &[]),
        ServerMessage::IntentResult { reason, .. } => with(
            catalog,
            "intent.rejected",
            &[(
                "reason",
                catalog.render(reason.as_deref().unwrap_or("log.write_refused"), &[]),
            )],
        ),
        ServerMessage::View {
            content: ViewContent::Position { name, .. },
            ..
        } => catalog.render("view.position", &[("name", name.clone())]),
        ServerMessage::View {
            content:
                ViewContent::Vessel {
                    name,
                    class_designation,
                    ..
                },
            ..
        } => with(
            catalog,
            "view.vessel",
            &[
                ("name", literal(name.clone())),
                ("class", catalog.render(class_designation, &[])),
            ],
        ),
        ServerMessage::View {
            content: ViewContent::Logbook { entries },
            ..
        } => {
            if entries.is_empty() {
                return catalog.render("view.logbook.empty", &[]);
            }
            let mut out = Rendered {
                text: String::new(),
                missing: vec![],
            };
            for (i, e) in entries.iter().enumerate() {
                let line = entry(catalog, e);
                if i > 0 {
                    out.text.push('\n');
                }
                out.text.push_str(&line.text);
                out.missing.extend(line.missing);
            }
            out
        }
        ServerMessage::HelloAccepted { .. } | ServerMessage::AuthAccepted {} => {
            literal(String::new())
        }
    }
}
