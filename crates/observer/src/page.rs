//! Plays the intentions and writes the page. Every text shown comes from the catalogue, the
//! world data, the intention list, or is an identifier (OBS-I4); everything inserted is escaped
//! (OBS-I5); nothing depends on the clock, a path or a hashed order (OBS-I3).

use std::collections::{BTreeMap, BTreeSet};

use kernel::{
    Claim, ClaimValue, EntityId, EntryContent, Fact, FactPayload, Intent, IntentBody, Kernel,
};
use po_catalog::Catalog;
use serde_json::Value;

use crate::curve::{self, Point};
use crate::intent_list::{INTENT_TYPE, ListError, ListedIntent};
use crate::{REGION, RunError, horizon};

/// Payload fields whose integer values are entity identifiers.
const ENTITY_FIELDS: [&str; 15] = [
    "author",
    "character",
    "component",
    "enclosing_place",
    "entity",
    "interface_port",
    "logbook",
    "moored_at",
    "organisation",
    "original_vessel",
    "place",
    "rights_holder",
    "robot",
    "system",
    "vessel",
];

const STYLE: &str =
    "body{font-family:sans-serif;max-width:60rem;margin:2rem auto;padding:0 1rem;line-height:1.5}
li{margin:.3rem 0}
dl{display:grid;grid-template-columns:max-content 1fr;gap:0 1rem;margin:.2rem 0}
dd{margin:0}
summary{cursor:pointer}
svg{display:block;max-width:100%;height:auto}
polyline{fill:none;stroke:currentColor;stroke-width:2}
line{stroke:currentColor;stroke-opacity:.3}
circle,text{fill:currentColor}
figure{margin:.5rem 0}
td,th{padding:0 .8rem;text-align:right}";

/// The page and the identifiers that had no translation, sorted.
#[derive(Debug)]
pub struct Page {
    pub html: String,
    pub missing: Vec<String>,
}

/// What became of one intention: the facts it appended, or the reason of its refusal.
enum Step {
    Accepted { first: usize, end: usize },
    Refused { reason: &'static str },
}

/// Submits the intentions in order, advances world time to `weeks` weeks if given, and writes
/// the page. No page when the duration cannot be reached.
pub fn observe(
    mut kernel: Kernel,
    intentions: &[ListedIntent],
    weeks: Option<u64>,
    catalog: &Catalog,
) -> Result<Page, RunError> {
    let end = match weeks {
        Some(weeks) => Some(horizon(weeks).ok_or(RunError::Duration)?),
        None => None,
    };
    if let Some(end) = end
        && let Some(position) = intentions.iter().position(|i| i.tick > end)
    {
        return Err(RunError::List(ListError::AfterHorizon {
            index: position + 1,
        }));
    }
    let genesis = kernel.fact_log().len();
    let steps: Vec<Step> = intentions
        .iter()
        .map(|intention| submit(&mut kernel, intention))
        .collect();
    // Without a duration, this only collects what failed on the deadlines the intentions reached.
    if let Some(end) = end.or_else(|| intentions.last().map(|i| i.tick)) {
        advance(&mut kernel, end)?;
    }
    let facts: Vec<&Fact> = kernel.fact_log().iter().collect();
    let mut writer = Writer::new(catalog, &facts);

    let mut body = element("h1", &writer.sentence("observer.title", &[]));
    body.push_str(&writer.summary(&facts, &steps));
    body.push_str(&writer.curves(&facts));
    body.push_str(&writer.genesis(&facts[..genesis]));
    body.push_str(&writer.timeline(&facts, intentions, &steps));
    body.push_str(&writer.elapsed(&facts[genesis..], intentions));

    let title = catalog.get("observer.title").unwrap_or("observer.title");
    let html = format!(
        "<!DOCTYPE html>\n<html lang=\"fr\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{}</title>\n<style>\n{STYLE}\n</style>\n</head>\n<body>\n{body}</body>\n</html>\n",
        escape(title)
    );
    Ok(Page {
        html,
        missing: writer.missing.into_iter().collect(),
    })
}

pub(crate) fn advance(kernel: &mut Kernel, tick: u64) -> Result<(), RunError> {
    let reactions = kernel
        .advance_to(tick)
        .expect("no fact is after the end of the observation");
    if reactions.errors.is_empty() && reactions.refusals.is_empty() {
        return Ok(());
    }
    Err(RunError::TimeAdvance {
        failures: reactions.errors.len(),
        refusals: reactions.refusals.len(),
    })
}

/// Submits one intention as the server would: the character is the session character and
/// prefixes the identifier.
fn submit(kernel: &mut Kernel, intention: &ListedIntent) -> Step {
    let intent = Intent {
        intent_id: format!("{}:{}", intention.character.0, intention.intent_id),
        character: intention.character,
        session_character: intention.character,
        body: IntentBody::LogbookEntryAdd {
            logbook: intention.logbook,
            category: intention.category.clone(),
            claim: intention.claim.clone(),
        },
    };
    let first = kernel.fact_log().len();
    match kernel.submit_intent(intention.tick, &intent) {
        Ok(_) => Step::Accepted {
            first,
            end: kernel.fact_log().len(),
        },
        Err(rejection) => Step::Refused {
            reason: rejection.reason(),
        },
    }
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

/// An element around HTML that is already escaped.
fn element(name: &str, inner: &str) -> String {
    format!("<{name}>{inner}</{name}>\n")
}

fn code(identifier: &str) -> String {
    format!("<code>{}</code>", escape(identifier))
}

struct Writer<'a> {
    catalog: &'a Catalog,
    missing: BTreeSet<String>,
    /// Proper nouns of the entities, from the creation facts.
    names: BTreeMap<EntityId, String>,
    /// Translation key of each logbook entry category, from its definition fact.
    categories: BTreeMap<String, String>,
    /// Translation keys of the name and the unit of each market good, by its code.
    goods: BTreeMap<i64, (String, String)>,
}

impl<'a> Writer<'a> {
    fn new(catalog: &'a Catalog, facts: &[&Fact]) -> Self {
        let mut names = BTreeMap::new();
        let mut categories = BTreeMap::new();
        let mut goods = BTreeMap::new();
        for fact in facts {
            match fact.payload() {
                FactPayload::PlaceCreationCompleted {
                    place,
                    name: Some(name),
                    ..
                } => {
                    names.insert(*place, name.clone());
                }
                FactPayload::CharacterCreationCompleted {
                    character, name, ..
                } => {
                    names.insert(*character, name.clone());
                }
                // The place a vessel constitutes takes the vessel's name.
                FactPayload::VesselRegistrationCompleted {
                    vessel,
                    place,
                    name,
                    ..
                } => {
                    names.insert(*vessel, name.clone());
                    names.insert(*place, name.clone());
                }
                FactPayload::LogbookEntryCategoryDefined {
                    category,
                    designation,
                    ..
                } => {
                    categories.insert(category.clone(), designation.clone());
                }
                FactPayload::MarketGoodDefined {
                    good,
                    designation,
                    unit,
                    ..
                } => {
                    goods.insert(*good, (designation.clone(), unit.clone()));
                }
                _ => {}
            }
        }
        Writer {
            catalog,
            missing: BTreeSet::new(),
            names,
            categories,
            goods,
        }
    }

    /// The sentence `id` as HTML, each `{name}` replaced by its HTML fragment in a single pass
    /// (an inserted value is never read as a placeholder). Without translation: the identifier
    /// followed by the fragments, and the identifier is reported.
    fn sentence(&mut self, id: &str, params: &[(&str, String)]) -> String {
        let Some(template) = self.catalog.get(id) else {
            self.missing.insert(id.to_owned());
            let mut out = code(id);
            for (_, fragment) in params {
                out.push(' ');
                out.push_str(fragment);
            }
            return out;
        };
        let mut out = String::new();
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            out.push_str(&escape(&rest[..open]));
            rest = &rest[open..];
            let found = params.iter().find_map(|(name, fragment)| {
                let after = rest[1..].strip_prefix(*name)?.strip_prefix('}')?;
                Some((fragment, after))
            });
            match found {
                Some((fragment, after)) => {
                    out.push_str(fragment);
                    rest = after;
                }
                None => {
                    out.push('{');
                    rest = &rest[1..];
                }
            }
        }
        out.push_str(&escape(rest));
        out
    }

    /// Proper name followed by the number; the number alone without a name.
    fn entity(&mut self, id: EntityId) -> String {
        let number = id.0.to_string();
        match self.names.get(&id).map(|name| escape(name)) {
            Some(name) => self.sentence("observer.entity.named", &[("name", name), ("id", number)]),
            None => self.sentence("observer.entity.unnamed", &[("id", number)]),
        }
    }

    /// A payload value; `field` is the name of the field that holds it.
    fn value(&mut self, field: &str, value: &Value) -> String {
        match value {
            Value::Null => self.sentence("observer.value.none", &[]),
            Value::Bool(true) => self.sentence("observer.value.yes", &[]),
            Value::Bool(false) => self.sentence("observer.value.no", &[]),
            Value::Number(n) => match n.as_u64() {
                Some(id) if ENTITY_FIELDS.contains(&field) => self.entity(EntityId(id)),
                _ => n.to_string(),
            },
            Value::String(text) => escape(text),
            Value::Array(items) if items.is_empty() => self.sentence("observer.value.none", &[]),
            Value::Array(items) => {
                let items: String = items
                    .iter()
                    .map(|item| element("li", &self.value(field, item)))
                    .collect();
                element("ul", &items)
            }
            Value::Object(fields) => {
                let fields: String = fields
                    .iter()
                    .map(|(name, inner)| {
                        element("dt", &code(name)) + &element("dd", &self.value(name, inner))
                    })
                    .collect();
                element("dl", &fields)
            }
        }
    }

    /// The sentence of a fact; without one, its type and its parameters (OBS-I6).
    fn fact(&mut self, fact: &Fact) -> String {
        if let FactPayload::LogbookEntryRecorded {
            logbook,
            category,
            content: EntryContent::Character { claim },
            ..
        } = fact.payload()
            && self.catalog.get("observer.fact.logbook_entry").is_some()
        {
            let logbook = self.entity(*logbook);
            let category = match self.categories.get(category).cloned() {
                Some(designation) => self.sentence(&designation, &[]),
                None => code(category),
            };
            let claim = self.claim(claim);
            return self.sentence(
                "observer.fact.logbook_entry",
                &[
                    ("logbook", logbook),
                    ("category", category),
                    ("claim", claim),
                ],
            );
        }
        // A payload is made of integers, strings, booleans, lists and maps with text keys.
        let payload = serde_json::to_value(fact.payload()).expect("a fact payload is valid JSON");
        let id = format!("fact.{}", fact.fact_type());
        if self.catalog.get(&id).is_some() {
            let params: Vec<(&str, String)> = payload
                .as_object()
                .into_iter()
                .flatten()
                .map(|(name, value)| (name.as_str(), self.value(name, value)))
                .collect();
            return self.sentence(&id, &params);
        }
        let parameters = self.value("", &payload);
        self.sentence(&id, &[("params", parameters)])
    }

    /// What a character claims, with the sentence of the claimed fact type when there is one.
    fn claim(&mut self, claim: &Claim) -> String {
        let id = format!("fact.{}", claim.claim_type);
        let params: Vec<(&str, String)> = claim
            .params
            .iter()
            .map(|(name, value)| {
                let fragment = match value {
                    ClaimValue::Entity(entity) => self.entity(*entity),
                    ClaimValue::Text(text) => escape(text),
                };
                (name.as_str(), fragment)
            })
            .collect();
        if self.catalog.get(&id).is_some() {
            return self.sentence(&id, &params);
        }
        let fields: String = params
            .iter()
            .map(|(name, fragment)| element("dt", &code(name)) + &element("dd", fragment))
            .collect();
        self.sentence(&id, &[("params", element("dl", &fields))])
    }

    fn section(&mut self, title: &str, content: &str) -> String {
        let heading = element("h2", &self.sentence(title, &[]));
        element("section", &(heading + content))
    }

    fn summary(&mut self, facts: &[&Fact], steps: &[Step]) -> String {
        let accepted = steps
            .iter()
            .filter(|step| matches!(step, Step::Accepted { .. }))
            .count();
        let tick = |fact: Option<&&Fact>| fact.map(|f| f.tick().to_string());
        let lines = [
            ("observer.summary.region", "region", Some(escape(REGION))),
            (
                "observer.summary.facts",
                "count",
                Some(facts.len().to_string()),
            ),
            ("observer.summary.first_tick", "tick", tick(facts.first())),
            ("observer.summary.last_tick", "tick", tick(facts.last())),
            (
                "observer.summary.accepted",
                "count",
                Some(accepted.to_string()),
            ),
            (
                "observer.summary.refused",
                "count",
                Some((steps.len() - accepted).to_string()),
            ),
        ];
        let items: String = lines
            .into_iter()
            .filter_map(|(id, name, value)| Some((id, name, value?)))
            .map(|(id, name, value)| element("li", &self.sentence(id, &[(name, value)])))
            .collect();
        self.section("observer.summary.title", &element("ul", &items))
    }

    /// One block per market line, by station then good: two drawings and the same values.
    fn curves(&mut self, facts: &[&Fact]) -> String {
        let curves = curve::curves(facts);
        let content: String = curves
            .iter()
            .map(|(&(station, good), points)| self.line(station, good, points))
            .collect();
        let content = if content.is_empty() {
            element("p", &self.sentence("observer.curve.empty", &[]))
        } else {
            content
        };
        self.section("observer.curve.title", &content)
    }

    fn line(&mut self, station: i64, good: i64, points: &[Point]) -> String {
        // The kernel opens no line for an undefined good or station.
        let (designation, unit) = self.goods[&good].clone();
        let name = self.sentence(&designation, &[]);
        let unit = self.sentence(&unit, &[]);
        let place = self.entity(EntityId(station.unsigned_abs()));
        let heading = self.sentence("observer.curve.line", &[("good", name), ("station", place)]);
        let price = self.sentence("observer.curve.price", &[("unit", unit.clone())]);
        let stock = self.sentence("observer.curve.stock", &[("unit", unit)]);
        let prices: Vec<(u64, i64)> = points.iter().map(|p| (p.tick, p.price)).collect();
        let stocks: Vec<(u64, i64)> = points.iter().map(|p| (p.tick, p.stock)).collect();
        let mut content = element("h3", &heading);
        content.push_str(&self.figure(&price, &prices));
        content.push_str(&self.figure(&stock, &stocks));

        let titles = [
            self.sentence("observer.curve.column.week", &[]),
            self.sentence("observer.curve.column.tick", &[]),
            price,
            stock,
        ];
        let head: String = titles.iter().map(|title| element("th", title)).collect();
        let rows: String = points
            .iter()
            .map(|p| {
                let cells = [
                    curve::week(p.tick).to_string(),
                    p.tick.to_string(),
                    p.price.to_string(),
                    p.stock.to_string(),
                ];
                let cells: String = cells.iter().map(|cell| element("td", cell)).collect();
                element("tr", &cells)
            })
            .collect();
        let table = element("thead", &element("tr", &head)) + &element("tbody", &rows);
        let summary = element("summary", &self.sentence("observer.curve.values", &[]));
        content.push_str(&format!(
            "<details class=\"values\">{summary}{}</details>\n",
            element("table", &table)
        ));
        format!("<article data-station=\"{station}\" data-good=\"{good}\">\n{content}</article>\n")
    }

    fn figure(&mut self, caption: &str, values: &[(u64, i64)]) -> String {
        let largest = curve::largest(values).to_string();
        let max = self.sentence("observer.curve.max", &[("value", largest)]);
        let mut week = |point: Option<&(u64, i64)>| {
            let week = point.map_or(0, |(tick, _)| curve::week(*tick));
            self.sentence("observer.curve.week", &[("week", week.to_string())])
        };
        let first = week(values.first());
        let last = week(values.last());
        let drawing = curve::drawing(values, &max, &first, &last);
        element("figure", &(element("figcaption", caption) + &drawing))
    }

    /// The facts after the genesis that no intention produced, collapsed.
    fn elapsed(&mut self, facts: &[&Fact], intentions: &[ListedIntent]) -> String {
        let submitted: BTreeSet<String> = intentions
            .iter()
            .map(|intent| format!("{}:{}", intent.character.0, intent.intent_id))
            .collect();
        let facts: Vec<&&Fact> = facts
            .iter()
            .filter(|fact| fact.produced_by().is_none_or(|id| !submitted.contains(id)))
            .collect();
        if facts.is_empty() {
            return String::new();
        }
        let count = facts.len().to_string();
        let summary = self.sentence("observer.elapsed.summary", &[("count", count)]);
        let items: String = facts.into_iter().map(|fact| self.item(fact)).collect();
        let inner = element("summary", &summary) + &element("ol", &items);
        let block = format!("<details class=\"elapsed\">{inner}</details>\n");
        self.section("observer.elapsed.title", &block)
    }

    /// A fact of a list: its sentence alone.
    fn item(&mut self, fact: &Fact) -> String {
        format!(
            "<li data-fact=\"{}\">{}</li>\n",
            escape(fact.id()),
            self.fact(fact)
        )
    }

    /// The genesis facts grouped by type, in order of first appearance, collapsed.
    fn genesis(&mut self, facts: &[&Fact]) -> String {
        let mut groups: Vec<(&str, Vec<&Fact>)> = Vec::new();
        for fact in facts {
            match groups.iter_mut().find(|(t, _)| *t == fact.fact_type()) {
                Some((_, group)) => group.push(fact),
                None => groups.push((fact.fact_type(), vec![fact])),
            }
        }
        let mut content = String::new();
        for (fact_type, group) in groups {
            let summary = self.sentence(
                "observer.genesis.group",
                &[
                    ("type", code(fact_type)),
                    ("count", group.len().to_string()),
                ],
            );
            let items: String = group.into_iter().map(|fact| self.item(fact)).collect();
            let inner = element("summary", &summary) + &element("ol", &items);
            content.push_str(&element("details", &inner));
        }
        self.section("observer.genesis.title", &content)
    }

    /// One element per intention, in processing order.
    fn timeline(&mut self, facts: &[&Fact], intentions: &[ListedIntent], steps: &[Step]) -> String {
        let mut content = element("p", &self.sentence("observer.note.claim", &[]));
        let mut items = String::new();
        for (position, (intention, step)) in intentions.iter().zip(steps).enumerate() {
            let inner = match step {
                // The deadlines the intention reached are recorded before its own fact.
                Step::Accepted { first, end } => facts[*first..*end]
                    .iter()
                    .filter(|fact| {
                        fact.produced_by()
                            == Some(
                                format!("{}:{}", intention.character.0, intention.intent_id)
                                    .as_str(),
                            )
                    })
                    .map(|fact| self.accepted(fact))
                    .collect(),
                Step::Refused { reason } => {
                    let character = self.entity(intention.character);
                    let reason = self.sentence(reason, &[]);
                    self.sentence(
                        "observer.timeline.refused",
                        &[
                            ("tick", intention.tick.to_string()),
                            ("character", character),
                            ("type", code(INTENT_TYPE)),
                            ("reason", reason),
                        ],
                    )
                }
            };
            items.push_str(&format!(
                "<li data-intent=\"{}\">{inner}</li>\n",
                position + 1
            ));
        }
        if items.is_empty() {
            content.push_str(&element(
                "p",
                &self.sentence("observer.timeline.empty", &[]),
            ));
        } else {
            content.push_str(&element("ol", &items));
        }
        self.section("observer.timeline.title", &content)
    }

    fn accepted(&mut self, fact: &Fact) -> String {
        let author = match fact.executor() {
            Some(author) => self.entity(author),
            None => self.sentence("observer.value.none", &[]),
        };
        let sentence = self.fact(fact);
        let line = self.sentence(
            "observer.timeline.accepted",
            &[
                ("tick", fact.tick().to_string()),
                ("rank", fact.sequence().to_string()),
                ("author", author),
                ("fact", sentence),
            ],
        );
        format!("<div data-fact=\"{}\">{line}</div>", escape(fact.id()))
    }
}
