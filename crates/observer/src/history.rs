//! History of a world advanced without any player
//! (`specs/noyau/prehistoire-histoire-et-carte.md`, `carte-tableau-de-bord.md`): every fact of the
//! FactLog, and the values of each station and vessel after each instant that changes them, all
//! taken from the FactLog alone (PH-I3).

use std::collections::{BTreeMap, BTreeSet};

use kernel::{
    Cargo, Credit, EntityId, Fact, FactPayload, Flight, Market, Owner, Population, RegionState,
    Replay, SystemSpec, TickDuration, VesselState,
};
use serde::Serialize;
use serde_json::{Map, Value};

/// Version of the history file.
const VERSION: u32 = 2;

// The fact types the launcher reads.
const PLACE_CREATED: &str = "place.creation.completed";
const GOOD_DEFINED: &str = "market.good.defined";
const CATEGORY_DEFINED: &str = "population.category.defined";
const LINE_DECLARED: &str = "market.line.declared";
const FLOWS_APPLIED: &str = "market.flows.applied";
const COHORT_DECLARED: &str = "cohort.declared";
const ACCOUNT_OPENED: &str = "credit.account.opened";
const CHARACTER_CREATED: &str = "character.creation.completed";
const VESSEL_TYPE_DEFINED: &str = "vessel.type.defined";
const MODEL_DEFINED: &str = "equipment.model.defined";
const PROPERTY_DEFINED: &str = "catalog.property.defined";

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
    types_vaisseau: Vec<Named>,
    modeles: Vec<Named>,
    proprietes: Vec<PropertyEntry>,
    vaisseaux: Vec<VesselEntry>,
    faits: Vec<Entry<'a>>,
}

/// A catalogue entry the map labels by its designation.
#[derive(Serialize)]
struct Named {
    id: String,
    designation: String,
}

#[derive(Serialize)]
struct PropertyEntry {
    id: String,
    designation: String,
    unite: String,
}

#[derive(Serialize)]
struct VesselEntry {
    id: i64,
    nom: String,
    immatriculation: String,
    r#type: String,
    pavillon: String,
    /// `None` for an owner the log does not name.
    proprietaire: Option<String>,
    capacite_reservoir: Option<i64>,
    capacite_caisson: Option<i64>,
    caracteristiques: Vec<Characteristic>,
    systemes: Vec<System>,
    points: Vec<VesselPoint>,
}

#[derive(Serialize)]
struct Characteristic {
    propriete: String,
    valeur: i64,
}

#[derive(Serialize)]
struct System {
    categorie: String,
    modules: Vec<Module>,
}

#[derive(Serialize)]
struct Module {
    id: i64,
    modele: String,
    etat: String,
}

#[derive(Serialize)]
struct VesselPoint {
    t_ms: u64,
    /// `None` for a vessel that is not moored.
    station: Option<i64>,
    carburant: Option<i64>,
    caissons: Vec<Container>,
}

#[derive(PartialEq, Serialize)]
struct Container {
    id: i64,
    bien: Option<i64>,
    quantite: i64,
    destinataire: Option<i64>,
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
    vessel_types: BTreeMap<String, String>,
    models: BTreeMap<String, String>,
    /// Designation and unit of each property.
    properties: BTreeMap<String, (String, String)>,
    vessels: BTreeMap<i64, Registration>,
}

/// What the registration of a vessel says.
struct Registration {
    name: String,
    permanent_identity: String,
    vessel_type: String,
    flag: String,
    owner: i64,
    systems: Vec<SystemSpec>,
}

/// An identifier as the history writes it.
fn number(id: EntityId) -> i64 {
    i64::try_from(id.0).expect("an identifier read from a fact fits")
}

impl Declarations {
    fn read(facts: &[&Fact], payloads: &[Map<String, Value>]) -> Self {
        let mut found = Self::default();
        for (fact, fields) in facts.iter().zip(payloads) {
            if let FactPayload::VesselRegistrationCompleted {
                vessel,
                owner,
                vessel_type,
                permanent_identity,
                name,
                flag,
                systems,
                ..
            } = fact.payload()
            {
                let (Owner::Character(owner) | Owner::Organisation(owner)) = owner;
                let registration = Registration {
                    name: name.clone(),
                    permanent_identity: permanent_identity.clone(),
                    vessel_type: vessel_type.clone(),
                    flag: flag.clone(),
                    owner: number(*owner),
                    systems: systems.clone(),
                };
                found.vessels.insert(number(*vessel), registration);
            }
            match fact.fact_type() {
                PLACE_CREATED => {
                    if let Some(place) = integer(fields, "place") {
                        found.names.insert(place, text(fields, "name"));
                    }
                }
                CHARACTER_CREATED => {
                    if let Some(character) = integer(fields, "character") {
                        found.names.insert(character, text(fields, "name"));
                    }
                }
                VESSEL_TYPE_DEFINED => {
                    let designation = text(fields, "designation");
                    let id = text(fields, "vessel_type");
                    found.vessel_types.insert(id, designation);
                }
                MODEL_DEFINED => {
                    let designation = text(fields, "designation");
                    let id = text(fields, "equipment_model");
                    found.models.insert(id, designation);
                }
                PROPERTY_DEFINED => {
                    let labels = (text(fields, "designation"), text(fields, "unit"));
                    found.properties.insert(text(fields, "property"), labels);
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

/// What a vessel is at an instant, as the kernel answers.
fn vessel_point(
    replay: &Replay,
    t_ms: u64,
    vessel: i64,
    registration: &Registration,
) -> VesselPoint {
    let id = entity(vessel).expect("a registered vessel");
    let station = match replay.vessel_state(id) {
        Ok(VesselState::Moored { station }) => Some(number(station)),
        _ => None,
    };
    let time = i64::try_from(t_ms).expect("a time within the history");
    let mut caissons: Vec<Container> = registration
        .systems
        .iter()
        .flat_map(|system| &system.components)
        .flat_map(|module| replay.containers_in(module.component))
        .map(|container| {
            let content = replay
                .cargo_container(container)
                .and_then(|found| found.content);
            Container {
                id: number(container),
                bien: content.map(|c| c.good),
                quantite: content.map_or(0, |c| c.quantity),
                destinataire: content.map(|c| number(c.owner)),
            }
        })
        .collect();
    caissons.sort_by_key(|container| container.id);
    VesselPoint {
        t_ms,
        station,
        carburant: replay.fuel_on_board(id, time).ok(),
        caissons,
    }
}

/// The values of the stations and vessels, instant after instant.
#[derive(Default)]
struct Values {
    market: Market,
    population: Population,
    credit: Credit,
    lines: BTreeMap<(i64, i64), Vec<MarketPoint>>,
    residents: BTreeMap<(i64, i64), Vec<PopulationPoint>>,
    accounts: BTreeMap<i64, Vec<AccountPoint>>,
    replay: Replay,
    vessels: BTreeMap<i64, Vec<VesselPoint>>,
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
            self.replay
                .apply(fact)
                .expect("the replay accepts every recorded fact");
            if let FactPayload::VesselRegistrationCompleted { vessel, .. } = fact.payload() {
                self.vessels.entry(number(*vessel)).or_default();
            }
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
        for (&vessel, points) in &mut self.vessels {
            let found = vessel_point(&self.replay, t_ms, vessel, &declared.vessels[&vessel]);
            if points.last().is_none_or(|last| {
                (last.station, last.carburant, &last.caissons)
                    != (found.station, found.carburant, &found.caissons)
            }) {
                points.push(found);
            }
        }
    }
}

/// A registered vessel: what its registration says, what the kernel computes on its modules,
/// and its points.
fn vessel_entry(
    replay: &Replay,
    declared: &Declarations,
    vessel: i64,
    points: Vec<VesselPoint>,
) -> VesselEntry {
    let registration = &declared.vessels[&vessel];
    let id = entity(vessel).expect("a registered vessel");
    let property = |name: &str| replay.vessel_property(id, name).ok();
    // The capacities are shown with what they bound.
    let bounds = [
        Flight::TANK_CAPACITY,
        Cargo::CONTAINER_CAPACITY,
        Cargo::CONTAINER_SLOTS,
    ];
    VesselEntry {
        id: vessel,
        nom: registration.name.clone(),
        immatriculation: registration.permanent_identity.clone(),
        r#type: registration.vessel_type.clone(),
        pavillon: registration.flag.clone(),
        proprietaire: declared.names.get(&registration.owner).cloned(),
        capacite_reservoir: property(Flight::TANK_CAPACITY),
        capacite_caisson: property(Cargo::CONTAINER_CAPACITY),
        caracteristiques: declared
            .properties
            .keys()
            .filter(|name| !bounds.contains(&name.as_str()))
            .filter_map(|name| {
                property(name).map(|valeur| Characteristic {
                    propriete: name.clone(),
                    valeur,
                })
            })
            .collect(),
        systemes: registration
            .systems
            .iter()
            .map(|system| System {
                categorie: system.category.clone(),
                modules: system
                    .components
                    .iter()
                    .map(|module| Module {
                        id: number(module.component),
                        modele: module.equipment_model.clone(),
                        etat: module.state.clone(),
                    })
                    .collect(),
            })
            .collect(),
        points,
    }
}

fn named(entries: &BTreeMap<String, String>) -> Vec<Named> {
    entries
        .iter()
        .map(|(id, designation)| Named {
            id: id.clone(),
            designation: designation.clone(),
        })
        .collect()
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

    let mut vaisseaux = Vec::new();
    for (vessel, points) in std::mem::take(&mut values.vessels) {
        vaisseaux.push(vessel_entry(&values.replay, &declared, vessel, points));
    }
    // A station where a vessel moors is named even without market, residents or account.
    let mut stations = declared.stations.clone();
    stations.extend(
        vaisseaux
            .iter()
            .flat_map(|vessel| &vessel.points)
            .filter_map(|point| point.station),
    );

    let document = History {
        version_format: VERSION,
        fin_ms,
        stations: stations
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
        types_vaisseau: named(&declared.vessel_types),
        modeles: named(&declared.models),
        proprietes: declared
            .properties
            .iter()
            .map(|(id, (designation, unite))| PropertyEntry {
                id: id.clone(),
                designation: designation.clone(),
                unite: unite.clone(),
            })
            .collect(),
        vaisseaux,
        faits,
    };
    serde_json::to_vec(&document).expect("a history is plain data")
}
