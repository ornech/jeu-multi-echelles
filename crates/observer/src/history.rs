//! History of a world advanced without any player
//! (`specs/noyau/prehistoire-histoire-et-carte.md`, `carte-tableau-de-bord.md`,
//! `carte-vaisseaux-en-mouvement.md`): every fact of the FactLog, the values of each station and
//! vessel after each instant that changes them, and the flights of the vessels, all taken from
//! the FactLog alone (PH-I3).

use std::collections::{BTreeMap, BTreeSet};

use kernel::{
    Credit, EntityId, Fact, FactPayload, Market, ModuleSpec, OrbitalPoint, Owner, Payload,
    Population, RegionState, Replay, SystemSpec, TickDuration, VesselState,
};
use serde::Serialize;
use serde_json::{Map, Value};

/// Version of the history file.
const VERSION: u32 = 3;
/// Equal intervals between the points of a flight, a setting of the tool.
const TRACK_INTERVALS: i128 = 16;

// The fact types the launcher reads.
const PLACE_CREATED: &str = "place.creation.completed";
const GOOD_DEFINED: &str = "market.good.defined";
const CATEGORY_DEFINED: &str = "population.category.defined";
const LINE_DECLARED: &str = "market.line.declared";
const FLOWS_APPLIED: &str = "market.flows.applied";
const COHORT_DECLARED: &str = "cohort.declared";
const ACCOUNT_OPENED: &str = "credit.account.opened";
const CHARACTER_CREATED: &str = "character.creation.completed";
const VESSEL_CLASS_DEFINED: &str = "vessel.class.defined";
const SYSTEM_DEFINED: &str = "vessel.system.defined";
const MODULE_DEFINED: &str = "vessel.module.defined";
const PROPERTY_DEFINED: &str = "catalog.property.defined";
const DESTINATION_PROGRAMMED: &str = "vessel.destination.programmed";
const FLIGHT_ARRIVED: &str = "vessel.flight.arrived";
const FLIGHT_EXHAUSTED: &str = "vessel.flight.exhausted";
const DOCKING_COMPLETED: &str = "vessel.docking.completed";
const REFUEL_COMPLETED: &str = "vessel.refuel.completed";
const CONTAINER_PURCHASED: &str = "cargo.container.purchased";
const CONTAINER_UNLOADED: &str = "cargo.container.unloaded";

/// The payload fields that name the station a fact concerns, the first one found winning.
const STATION_FIELDS: [&str; 4] = ["station", "place", "seller", "moored_at"];
/// The field that names a vessel in a declared fact.
const VESSEL_FIELD: &str = "vessel_id";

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
    classes_vaisseau: Vec<Named>,
    modules: Vec<Named>,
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
    classe: String,
    pavillon: String,
    /// `None` for an owner the log does not name.
    proprietaire: Option<String>,
    capacite_reservoir: Option<i64>,
    capacite_caisson: Option<i64>,
    caracteristiques: Vec<Characteristic>,
    systemes: Vec<System>,
    points: Vec<VesselPoint>,
    vols: Vec<FlightEntry>,
}

#[derive(Serialize)]
struct FlightEntry {
    depart_ms: u64,
    bascule_ms: u64,
    /// Planned arrival.
    arrivee_ms: u64,
    /// When the vessel arrives, or runs dry.
    fin_ms: u64,
    origine: i64,
    destination: i64,
    panne: bool,
    point_depart: Point,
    point_arrivee: Point,
    points: Vec<TrackPoint>,
}

/// A point of the common plane of the kernel, in metres.
#[derive(Serialize)]
struct Point {
    x_m: i64,
    y_m: i64,
}

#[derive(Serialize)]
struct TrackPoint {
    t_ms: u64,
    x_m: i64,
    y_m: i64,
    vx_mm_s: i64,
    vy_mm_s: i64,
}

/// A call step: what a fact makes a vessel do at a station.
#[derive(Serialize)]
struct Step {
    genre: &'static str,
    /// `None` for a vessel that runs dry.
    station: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bien: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    quantite: Option<i64>,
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
    vaisseau: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    etape: Option<Step>,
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
    vessel_classes: BTreeMap<String, String>,
    models: BTreeMap<String, String>,
    /// Designation and unit of each property.
    properties: BTreeMap<String, (String, String)>,
    vessels: BTreeMap<i64, Registration>,
    /// Vessel of each installed system and module.
    components: BTreeMap<i64, i64>,
}

/// What the registration of a vessel says.
struct Registration {
    name: String,
    permanent_identity: String,
    vessel_class: String,
    flag: String,
    owner: i64,
    systems: Vec<SystemSpec>,
    modules: Vec<ModuleSpec>,
}

/// The vessel a fact names.
fn named_vessel(fact: &Fact, fields: &Map<String, Value>) -> Option<i64> {
    match fact.payload() {
        FactPayload::VesselRegistrationCompleted { vessel, .. }
        | FactPayload::VesselDepartureOccurred { vessel, .. } => Some(number(*vessel)),
        FactPayload::LogbookCreationCompleted {
            original_vessel, ..
        } => Some(number(*original_vessel)),
        _ => integer(fields, VESSEL_FIELD),
    }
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
                vessel_class,
                permanent_identity,
                name,
                flag,
                systems,
                modules,
                ..
            } = fact.payload()
            {
                let (Owner::Character(owner) | Owner::Organisation(owner)) = owner;
                let registration = Registration {
                    name: name.clone(),
                    permanent_identity: permanent_identity.clone(),
                    vessel_class: vessel_class.clone(),
                    flag: flag.clone(),
                    owner: number(*owner),
                    systems: systems.clone(),
                    modules: modules.clone(),
                };
                for component in systems
                    .iter()
                    .flat_map(|system| &system.components)
                    .map(|component| component.component)
                {
                    found.components.insert(number(component), number(*vessel));
                }
                for module in modules {
                    found
                        .components
                        .insert(number(module.installed_module), number(*vessel));
                }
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
                VESSEL_CLASS_DEFINED => {
                    let designation = text(fields, "designation");
                    let id = text(fields, "vessel_class");
                    found.vessel_classes.insert(id, designation);
                }
                SYSTEM_DEFINED => {
                    let designation = text(fields, "designation");
                    let id = text(fields, "onboard_system");
                    found.models.insert(id, designation);
                }
                MODULE_DEFINED => {
                    let designation = text(fields, "designation");
                    let id = text(fields, "module");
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

    /// The vessel a fact names, or that carrying the container it names, or that of its cause.
    /// A container stays in its hold: `replay` may stand at any instant after the fact.
    fn carrier(
        &self,
        fact: &Fact,
        fields: &Map<String, Value>,
        replay: &Replay,
        of_cause: Option<i64>,
    ) -> Option<i64> {
        named_vessel(fact, fields)
            .filter(|vessel| self.vessels.contains_key(vessel))
            .or_else(|| {
                let container = integer(fields, "container").and_then(entity)?;
                let hold = number(replay.cargo_container(container)?.hold()?);
                self.components.get(&hold).copied()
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
        .modules
        .iter()
        .flat_map(|module| replay.containers_in(module.installed_module))
        .map(|container| {
            let content = replay
                .cargo_container(container)
                .and_then(|found| found.content());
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
        // A course starting within the minute of the tick cannot answer at its start: read its end.
        carburant: replay
            .fuel_on_board(id, time)
            .or_else(|_| {
                replay.fuel_on_board(id, time + TickDuration::REGION_DEFAULT_MS.cast_signed() - 1)
            })
            .ok(),
        caissons,
    }
}

/// A time of the world as the history writes it.
fn instant_of(time_ms: i64) -> u64 {
    u64::try_from(time_ms).expect("a time of a flight")
}

/// The flight a vessel starts at `t_ms`, as the kernel answers at each of its points up to the
/// end of the history.
fn flight_entry(replay: &Replay, t_ms: u64, vessel: EntityId, end_ms: u64) -> Option<FlightEntry> {
    let at = |time_ms| replay.flight_progress(vessel, time_ms).ok().flatten();
    let flight = at(i64::try_from(t_ms).expect("a time within the history"))?;
    let length = i128::from(flight.end_ms - flight.departure_ms);
    let mut times: BTreeSet<i64> = (0..=TRACK_INTERVALS)
        .map(|i| flight.departure_ms + (length * i / TRACK_INTERVALS) as i64)
        .collect();
    if flight.switch_at_ms <= flight.end_ms {
        times.insert(flight.switch_at_ms);
    }
    // A flight the history cuts has a last point at its end.
    let last = i64::try_from(end_ms).expect("a time within the history");
    if flight.end_ms > last {
        times.retain(|&time| time <= last);
        times.insert(last);
    }
    let points = times
        .into_iter()
        .map(|time| {
            let found = at(time).expect("a time of the flight");
            TrackPoint {
                t_ms: instant_of(time),
                x_m: found.position.x_m,
                y_m: found.position.y_m,
                vx_mm_s: found.velocity_mm_s.0,
                vy_mm_s: found.velocity_mm_s.1,
            }
        })
        .collect();
    let point = |found: OrbitalPoint| Point {
        x_m: found.x_m,
        y_m: found.y_m,
    };
    Some(FlightEntry {
        depart_ms: instant_of(flight.departure_ms),
        bascule_ms: instant_of(flight.switch_at_ms),
        arrivee_ms: instant_of(flight.arrival_ms),
        fin_ms: instant_of(flight.end_ms),
        origine: number(flight.origin),
        destination: number(flight.destination),
        panne: flight.runs_dry,
        point_depart: point(flight.departure_point),
        point_arrivee: point(flight.arrival_point),
        points,
    })
}

/// The call step a fact other than a departure records.
fn step(kind: &str, fields: &Map<String, Value>) -> Option<Step> {
    // Kind, field naming the station, whether a good and a quantity go with it.
    let (genre, place, good, quantity) = match kind {
        FLIGHT_ARRIVED => ("arrivee", "station", false, false),
        DOCKING_COMPLETED => ("amarrage", "station", false, false),
        CONTAINER_UNLOADED => ("dechargement", "station", true, true),
        CONTAINER_PURCHASED => ("chargement", "seller", true, true),
        REFUEL_COMPLETED => ("plein", "station", false, true),
        FLIGHT_EXHAUSTED => ("panne", "", false, false),
        _ => return None,
    };
    let read = |wanted: bool, name| integer(fields, name).filter(|_| wanted);
    Some(Step {
        genre,
        station: integer(fields, place),
        bien: read(good, "good"),
        quantite: read(quantity, "quantity"),
    })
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
    flights: BTreeMap<i64, Vec<FlightEntry>>,
    /// The call step of each fact taken into account, in their order.
    steps: Vec<Option<Step>>,
}

fn entity(id: i64) -> Option<EntityId> {
    u64::try_from(id).ok().map(EntityId)
}

impl Values {
    fn flying(&self, vessel: EntityId) -> bool {
        let state = self.replay.vessel_state(vessel);
        matches!(state, Ok(VesselState::InFlight { .. }))
    }

    /// Takes into account every fact of one instant, then writes the points it changes. The
    /// history ends at `end_ms`.
    fn instant(
        &mut self,
        t_ms: u64,
        end_ms: u64,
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
            // A programming followed by a flight is a departure.
            let programmed = (fact.fact_type() == DESTINATION_PROGRAMMED)
                .then(|| integer(fields, VESSEL_FIELD).and_then(entity))
                .flatten()
                .filter(|&vessel| !self.flying(vessel));
            self.replay
                .apply(fact)
                .expect("the replay accepts every recorded fact");
            let departure =
                programmed.and_then(|v| Some((v, flight_entry(&self.replay, t_ms, v, end_ms)?)));
            self.steps.push(match departure {
                Some((vessel, flight)) => {
                    let station = Some(flight.origine);
                    self.flights.entry(number(vessel)).or_default().push(flight);
                    Some(Step {
                        genre: "depart",
                        station,
                        bien: None,
                        quantite: None,
                    })
                }
                None => step(fact.fact_type(), fields),
            });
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
    vols: Vec<FlightEntry>,
) -> VesselEntry {
    let registration = &declared.vessels[&vessel];
    let id = entity(vessel).expect("a registered vessel");
    let property = |name: &str| replay.vessel_property(id, name).ok();
    // The capacities are shown with what they bound.
    let tank = replay.tank_capacity_property();
    let (slots, capacity) = replay.container_properties();
    let bounds = [tank, capacity, slots];
    VesselEntry {
        id: vessel,
        nom: registration.name.clone(),
        immatriculation: registration.permanent_identity.clone(),
        classe: registration.vessel_class.clone(),
        pavillon: registration.flag.clone(),
        proprietaire: declared.names.get(&registration.owner).cloned(),
        capacite_reservoir: tank.and_then(property),
        capacite_caisson: capacity.and_then(property),
        caracteristiques: declared
            .properties
            .keys()
            .filter(|name| !bounds.contains(&Some(name.as_str())))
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
                        modele: module.onboard_system.clone(),
                        etat: module.state.clone(),
                    })
                    .collect(),
            })
            .collect(),
        points,
        vols,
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

/// The history file of `facts`, a whole FactLog in its order, up to `fin_ms`, of a world whose
/// zero state holds `zero` (empty for a world born by facts). The objects of the zero state are
/// followed as facts of tick 0 between the definitions and the checkpoint, and are not listed:
/// only the facts of the FactLog are (`specs/noyau/histoire-du-monde-de-depart.md`, 2.2). Same
/// facts, same bytes (PH-I1, HDD-I1).
pub fn history(zero: &[FactPayload], recorded: &[&Fact], fin_ms: u64) -> Vec<u8> {
    let zero: Vec<Fact> = zero.iter().cloned().map(Fact::of_zero_state).collect();
    // The objects enter before the checkpoint of tick 0, after the definitions.
    let at = recorded
        .iter()
        .position(|fact| fact.payload().as_checkpoint().is_some())
        .unwrap_or_else(|| recorded.iter().take_while(|fact| fact.tick() == 0).count());
    let facts: Vec<&Fact> = recorded[..at]
        .iter()
        .copied()
        .chain(&zero)
        .chain(recorded[at..].iter().copied())
        .collect();
    let facts = facts.as_slice();
    let payloads: Vec<Map<String, Value>> = facts.iter().map(|fact| payload(fact)).collect();
    let declared = Declarations::read(facts, &payloads);
    let time = |fact: &Fact| fact.tick() * TickDuration::REGION_DEFAULT_MS;

    let mut values = Values::default();
    let mut start = 0;
    for instant in facts.chunk_by(|a, b| a.tick() == b.tick()) {
        let end = start + instant.len();
        let t_ms = time(instant[0]);
        values.instant(t_ms, fin_ms, instant, &payloads[start..end], &declared);
        start = end;
    }

    // The station and the vessel each fact concerns.
    let mut concerned: BTreeMap<&str, (Option<i64>, Option<i64>)> = BTreeMap::new();
    let faits = facts
        .iter()
        .zip(&payloads)
        .zip(std::mem::take(&mut values.steps))
        .filter(|((fact, _), _)| !fact.is_of_zero_state())
        .map(|((fact, champs), etape)| {
            let of_cause = fact
                .causation()
                .and_then(|cause| concerned.get(cause).copied())
                .unwrap_or_default();
            let station = declared.concerned(champs, of_cause.0);
            let vaisseau = declared.carrier(fact, champs, &values.replay, of_cause.1);
            concerned.insert(fact.id(), (station, vaisseau));
            Entry {
                t_ms: time(fact),
                r#type: fact.fact_type(),
                station,
                vaisseau,
                etape,
                champs,
            }
        })
        .collect();

    let mut vaisseaux = Vec::new();
    for (vessel, points) in std::mem::take(&mut values.vessels) {
        let vols = values.flights.remove(&vessel).unwrap_or_default();
        let entry = vessel_entry(&values.replay, &declared, vessel, points, vols);
        vaisseaux.push(entry);
    }
    // A station a vessel moors at or flies between is named even without market, residents or
    // account.
    let mut stations = declared.stations.clone();
    stations.extend(
        vaisseaux
            .iter()
            .flat_map(|vessel| &vessel.points)
            .filter_map(|point| point.station),
    );
    stations.extend(
        vaisseaux
            .iter()
            .flat_map(|vessel| &vessel.vols)
            .flat_map(|flight| [flight.origine, flight.destination]),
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
        classes_vaisseau: named(&declared.vessel_classes),
        modules: named(&declared.models),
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
