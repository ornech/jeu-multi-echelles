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

/// An amount in credits, at the display scale the world declares, with the credit sign: a C
/// struck through where the dollar's S stands (A12; the scale is data, `unite.json`).
fn credit(milliemes: i64, decimals: i64) -> String {
    let negative = milliemes < 0;
    let value = milliemes.unsigned_abs();
    let width = usize::try_from(decimals).unwrap_or(0);
    let scale = 10u64
        .checked_pow(u32::try_from(decimals).unwrap_or(0))
        .unwrap_or(1);
    let mut text = String::from("\u{20A1}");
    if negative {
        text.insert(0, '-');
    }
    text.push_str(&grouped(value / scale));
    if width > 0 {
        text.push(',');
        text.push_str(&format!("{:0width$}", value % scale));
    }
    text
}

/// `value` with its thousands grouped by a non-breaking space, so it never wraps.
fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{00A0}');
        }
        out.push(digit);
    }
    out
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
        | ServerMessage::Pilot { .. }
        | ServerMessage::Systems { .. } => Rendered {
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
        ServerMessage::View {
            content:
                ViewContent::DeliveryContracts {
                    contracts,
                    payment_decimals,
                    ..
                },
            ..
        } => {
            if contracts.is_empty() {
                return catalog.render("view.delivery_contracts.empty", &[]);
            }
            let mut out = Rendered {
                text: String::new(),
                missing: vec![],
            };
            for (index, contract) in contracts.iter().enumerate() {
                let status = catalog.render(&format!("delivery.status.{}", contract.status), &[]);
                let good = catalog.render(&contract.good_designation, &[]);
                let unit = catalog.render(&contract.unit, &[]);
                let line = with(
                    catalog,
                    "view.delivery_contract",
                    &[
                        ("contract", literal(contract.contract.to_string())),
                        ("destination", literal(contract.destination_name.clone())),
                        ("good", good),
                        ("unit", unit),
                        ("quantity", literal(contract.quantity.to_string())),
                        (
                            "payment",
                            literal(credit(contract.payment, *payment_decimals)),
                        ),
                        ("status", status),
                    ],
                );
                if index > 0 {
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

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::message::{DeliveryContract, ViewContent};

    #[test]
    fn delivery_contracts_are_rendered_in_french() {
        let message = ServerMessage::View {
            request: 4,
            content: ViewContent::DeliveryContracts {
                station: 5,
                payment_decimals: 3,
                contracts: vec![DeliveryContract {
                    contract: 4,
                    destination: 6,
                    destination_name: "Station capitale de Kourou".into(),
                    good: 10,
                    good_designation: "good.sugar".into(),
                    unit: "unit.kilogram".into(),
                    quantity: 100,
                    payment: 150_000,
                    status: "available".into(),
                    vessel: None,
                    container: None,
                }],
            },
        };
        let rendered = render(&Catalog::french(), &message);
        assert!(rendered.missing.is_empty(), "{:?}", rendered.missing);
        assert_eq!(
            rendered.text,
            "Contrat 4 — disponible\nSucre : 100 kilogramme\nVers : Station capitale de Kourou\nPaiement : ₡150,000"
        );
    }

    /// CO-T20 (`specs/noyau/conservation.md`): an amount is an integer in the indivisible unit,
    /// converted at the declared display scale, never a float.
    #[test]
    fn an_amount_uses_the_declared_scale() {
        assert_eq!(credit(1587, 3), "₡1,587");
        assert_eq!(credit(150_000, 3), "₡150,000");
        assert_eq!(credit(10_000_000_000, 3), "₡10\u{00A0}000\u{00A0}000,000");
        assert_eq!(credit(1500, 0), "₡1\u{00A0}500");
    }
}
