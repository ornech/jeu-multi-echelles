//! History of a world advanced without any player
//! (`specs/noyau/prehistoire-histoire-et-carte.md`): every fact of the FactLog, and the values of
//! each station after each instant that changes them, all taken from the FactLog alone (PH-I3).

use std::collections::{BTreeMap, BTreeSet};

use kernel::{Credit, EntityId, Fact, Market, Population, RegionState, TickDuration};
use serde::Serialize;
use serde_json::{Map, Value};

/// Version of the history file.
const VERSION: u32 = 1;

// The fact types the launcher reads.
const PLACE_CREATED: &str = "place.creation.completed";
const GOOD_DEFINED: &str = "market.good.defined";
const CATEGORY_DEFINED: &str = "population.category.defined";
const LINE_DECLARED: &str = "market.line.declared";
const FLOWS_APPLIED: &str = "market.flows.applied";
const COHORT_DECLARED: &str = "cohort.declared";
const ACCOUNT_OPENED: &str = "credit.account.opened";

/// The payload fields that name the station a fact concerns, the first one found winning.
const STATION_FIELDS: [&str; 4] = ["station", "place", "seller", "moored_at"];

#[derive(Serialize)]
struct History<'a> {
    version_format: u32,
    fin_ms: u64,
    stations: Vec<Station>,
    biens: Vec<Good>,
    categories: Vec<Category>,
    marches: Vec<MarketSeries>,
    populations: Vec<PopulationSeries>,
    caisses: Vec<AccountSeries>,
    faits: Vec<Entry<'a>>,
}

#[derive(Serialize)]
struct Station {
    id: i64,
    nom: String,
}

#[derive(Serialize)]
struct Good {
    id: i64,
    designation: String,
    unite: String,
}

#[derive(Serialize)]
struct Category {
    id: i64,
    designation: String,
}

#[derive(Serialize)]
struct MarketSeries {
    station: i64,
    bien: i64,
    points: Vec<MarketPoint>,
}

#[derive(Serialize)]
struct MarketPoint {
    t_ms: u64,
    stock: i64,
    prix: i64,
    non_servie: i64,
}

#[derive(Serialize)]
struct PopulationSeries {
    station: i64,
    categorie: i64,
    points: Vec<PopulationPoint>,
}

#[derive(Serialize)]
struct PopulationPoint {
    t_ms: u64,
    adultes: i64,
    enfants: i64,
}

#[derive(Serialize)]
struct AccountSeries {
    station: i64,
    points: Vec<AccountPoint>,
}

#[derive(Serialize)]
struct AccountPoint {
    t_ms: u64,
    solde: i64,
}

#[derive(Serialize)]
struct Entry<'a> {
    t_ms: u64,
    r#type: &'a str,
    station: Option<i64>,
    champs: &'a Map<String, Value>,
}

fn integer(fields: &Map<String, Value>, name: &str) -> Option<i64> {
    fields.get(name).and_then(Value::as_i64)
}

fn text(fields: &Map<String, Value>, name: &str) -> String {
    fields
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// The payload of a fact, as it is recorded.
fn payload(fact: &Fact) -> Map<String, Value> {
    let bytes = fact
        .canonical_bytes()
        .expect("a recorded fact has a canonical form");
    let mut recorded: Value =
        serde_json::from_slice(&bytes).expect("the canonical form of a fact is JSON");
    match recorded["payload"].take() {
        Value::Object(fields) => fields,
        _ => Map::new(),
    }
}

/// What the whole log declares, before any value is followed.
#[derive(Default)]
struct Declarations {
    names: BTreeMap<i64, String>,
    goods: BTreeMap<i64, (String, String)>,
    categories: BTreeMap<i64, String>,
    stations: BTreeSet<i64>,
    accounts: BTreeSet<i64>,
    /// Station of each cohort.
    cohorts: BTreeMap<i64, i64>,
}

impl Declarations {
    fn read(facts: &[&Fact], payloads: &[Map<String, Value>]) -> Self {
        let mut found = Self::default();
        for (fact, fields) in facts.iter().zip(payloads) {
            match fact.fact_type() {
                PLACE_CREATED => {
                    if let Some(place) = integer(fields, "place") {
                        found.names.insert(place, text(fields, "name"));
                    }
                }
                GOOD_DEFINED => {
                    if let Some(good) = integer(fields, "good") {
                        let labels = (text(fields, "designation"), text(fields, "unit"));
                        found.goods.insert(good, labels);
                    }
                }
                CATEGORY_DEFINED => {
                    if let Some(category) = integer(fields, "category") {
                        let designation = text(fields, "designation");
                        found.categories.insert(category, designation);
                    }
                }
                LINE_DECLARED => found.stations.extend(integer(fields, "station")),
                COHORT_DECLARED => {
                    if let (Some(cohort), Some(station)) =
                        (integer(fields, "cohort"), integer(fields, "station"))
                    {
                        found.cohorts.insert(cohort, station);
                        found.stations.insert(station);
                    }
                }
                ACCOUNT_OPENED => {
                    let station = integer(fields, "station");
                    found.stations.extend(station);
                    found.accounts.extend(station);
                }
                _ => {}
            }
        }
        found
    }

    /// The station a fact names, or that of the cohort it names, or that of its cause.
    fn concerned(&self, fields: &Map<String, Value>, of_cause: Option<i64>) -> Option<i64> {
        STATION_FIELDS
            .iter()
            .filter_map(|name| integer(fields, name))
            .find(|station| self.stations.contains(station))
            .or_else(|| {
                integer(fields, "cohort").and_then(|cohort| self.cohorts.get(&cohort).copied())
            })
            .or(of_cause)
    }
}

/// The values of the stations, instant after instant.
#[derive(Default)]
struct Values {
    market: Market,
    population: Population,
    credit: Credit,
    lines: BTreeMap<(i64, i64), Vec<MarketPoint>>,
    residents: BTreeMap<(i64, i64), Vec<PopulationPoint>>,
    accounts: BTreeMap<i64, Vec<AccountPoint>>,
}

fn entity(id: i64) -> Option<EntityId> {
    u64::try_from(id).ok().map(EntityId)
}

impl Values {
    /// Takes into account every fact of one instant, then writes the points it changes.
    fn instant(
        &mut self,
        t_ms: u64,
        facts: &[&Fact],
        payloads: &[Map<String, Value>],
        declared: &Declarations,
    ) {
        // A line gets a point at each of its deadlines, with the demand it could not serve.
        let mut deadlines = BTreeMap::new();
        for (fact, fields) in facts.iter().zip(payloads) {
            self.market
                .apply(fact)
                .expect("the market accepts every recorded fact");
            self.population
                .apply(fact)
                .expect("the population accepts every recorded fact");
            self.credit
                .apply(fact)
                .expect("the accounts accept every recorded fact");
            match fact.fact_type() {
                LINE_DECLARED => {
                    if let (Some(station), Some(good)) =
                        (integer(fields, "station"), integer(fields, "good"))
                    {
                        self.lines.entry((station, good)).or_default();
                    }
                }
                FLOWS_APPLIED => {
                    if let (Some(station), Some(good), Some(unmet)) = (
                        integer(fields, "station"),
                        integer(fields, "good"),
                        integer(fields, "unmet"),
                    ) {
                        deadlines.insert((station, good), unmet);
                    }
                }
                _ => {}
            }
        }
        for (&(station, good), points) in &mut self.lines {
            let line = self.market.line(station, good).expect("a declared line");
            let deadline = deadlines.get(&(station, good)).copied();
            let non_servie =
                deadline.unwrap_or_else(|| points.last().map_or(0, |last| last.non_servie));
            let changed = points.last().is_none_or(|last| {
                (last.stock, last.prix, last.non_servie) != (line.stock, line.price, non_servie)
            });
            if deadline.is_some() || changed {
                points.push(MarketPoint {
                    t_ms,
                    stock: line.stock,
                    prix: line.price,
                    non_servie,
                });
            }
        }
        let mut residents: BTreeMap<(i64, i64), (i64, i64)> = BTreeMap::new();
        for (_, cohort) in self.population.cohorts() {
            let station = i64::try_from(cohort.station.0).expect("a declared station");
            let total = residents.entry((station, cohort.category)).or_default();
            total.0 += cohort.headcount;
            total.1 += cohort.children;
        }
        for (key, (adultes, enfants)) in residents {
            let points = self.residents.entry(key).or_default();
            if points
                .last()
                .is_none_or(|last| (last.adultes, last.enfants) != (adultes, enfants))
            {
                points.push(PopulationPoint {
                    t_ms,
                    adultes,
                    enfants,
                });
            }
        }
        for &station in &declared.accounts {
            let Some(solde) = entity(station).and_then(|id| self.credit.balance(id)) else {
                continue;
            };
            let points = self.accounts.entry(station).or_default();
            if points.last().is_none_or(|last| last.solde != solde) {
                points.push(AccountPoint { t_ms, solde });
            }
        }
    }
}

/// The history file of `facts`, a whole FactLog in its order, up to `fin_ms`. Same facts, same
/// bytes (PH-I1).
pub fn history(facts: &[&Fact], fin_ms: u64) -> Vec<u8> {
    let payloads: Vec<Map<String, Value>> = facts.iter().map(|fact| payload(fact)).collect();
    let declared = Declarations::read(facts, &payloads);
    let time = |fact: &Fact| fact.tick() * TickDuration::REGION_DEFAULT_MS;

    let mut values = Values::default();
    let mut start = 0;
    for instant in facts.chunk_by(|a, b| a.tick() == b.tick()) {
        let end = start + instant.len();
        values.instant(time(instant[0]), instant, &payloads[start..end], &declared);
        start = end;
    }

    let mut concerned: BTreeMap<&str, Option<i64>> = BTreeMap::new();
    let faits = facts
        .iter()
        .zip(&payloads)
        .map(|(fact, champs)| {
            let of_cause = fact
                .causation()
                .and_then(|cause| concerned.get(cause).copied().flatten());
            let station = declared.concerned(champs, of_cause);
            concerned.insert(fact.id(), station);
            Entry {
                t_ms: time(fact),
                r#type: fact.fact_type(),
                station,
                champs,
            }
        })
        .collect();

    let document = History {
        version_format: VERSION,
        fin_ms,
        stations: declared
            .stations
            .iter()
            .map(|&id| Station {
                id,
                nom: declared.names.get(&id).cloned().unwrap_or_default(),
            })
            .collect(),
        biens: declared
            .goods
            .iter()
            .map(|(&id, (designation, unite))| Good {
                id,
                designation: designation.clone(),
                unite: unite.clone(),
            })
            .collect(),
        categories: declared
            .categories
            .iter()
            .map(|(&id, designation)| Category {
                id,
                designation: designation.clone(),
            })
            .collect(),
        marches: values
            .lines
            .into_iter()
            .map(|((station, bien), points)| MarketSeries {
                station,
                bien,
                points,
            })
            .collect(),
        populations: values
            .residents
            .into_iter()
            .map(|((station, categorie), points)| PopulationSeries {
                station,
                categorie,
                points,
            })
            .collect(),
        caisses: values
            .accounts
            .into_iter()
            .map(|(station, points)| AccountSeries { station, points })
            .collect(),
        faits,
    };
    serde_json::to_vec(&document).expect("a history is plain data")
}
