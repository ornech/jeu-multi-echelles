//! Acceptance tests: runs every `.feature` file under `tests/features/`.
//! Step definitions contain no game logic; they only call the public API
//! of the kernel (see docs/decisions/2026-11-22-workflow-gherkin.md).

mod anchored;
mod bill_steps;
#[path = "common/cabin_steps.rs"]
mod cabin_steps;
mod canteen_steps;
mod cargo_steps;
mod common;
mod credit_steps;
mod delivery_payment_steps;
mod distress_steps;
mod dock_steps;
mod flight_steps;
mod graph_steps;
mod market_steps;
mod market_support;
mod needs_steps;
mod orbit_steps;
mod population_steps;
mod population_support;
mod port_layout_steps;
mod preset_steps;
mod propulsion_steps;
mod rendezvous_steps;
mod rescue_steps;
mod resumption_steps;
mod rules;
mod supply_steps;
mod supply_support;
mod thrust_steps;

use std::collections::BTreeMap;

use cucumber::tag::Ext as _;
use cucumber::{World as _, given, then, when};
use kernel::{
    Claim, ClaimParams, ClaimValue, EntityId, EntryContent, FactPayload, Intent, IntentBody,
    Kernel, MineSpec, MineState, Owner, ParamKind,
};

/// State shared by the steps of ONE scenario (a fresh one per scenario).
#[derive(Debug, cucumber::World)]
struct KernelWorld {
    kernel: Kernel,
    /// The definition facts of the test catalogue are in the log.
    catalog_loaded: bool,
    /// Test-side mapping from the names used in the scenarios to entity ids.
    ids: BTreeMap<String, EntityId>,
    next_id: u64,
    tick: u64,
    /// Identifier of the last world fact recorded (the cause to look for).
    cause_id: Option<String>,
    /// Vessel of the last world fact recorded.
    vessel: Option<EntityId>,
    /// Test-side memory: logbook holder name -> vessel name (steps B and C).
    original_of: BTreeMap<String, String>,
    /// Number of entries of the logbook before the world fact (refused example).
    entries_before: usize,
    /// Reason of the last rejected intention, if any.
    rejection: Option<&'static str>,
    /// Identifier and fact of the last accepted intention.
    accepted: Option<(String, String)>,
    /// Result of the last query, and the size of the fact log before it.
    query: Option<QueryResult>,
    facts_before_query: usize,
    /// Mine steps: specification read from the catalogue, state, last refusal.
    mine: Option<(MineSpec, MineState)>,
    mine_refusal: Option<String>,
    stock_before: u64,
    reserve_before: u64,
    parts_before: u64,
    /// Anchored-load steps: the log, its snapshot and the last outcome.
    anchored: Option<anchored::Anchored>,
    /// Rule steps: the rules of the scenario and what they produced.
    rules: rules::Rules,
    /// Station market steps.
    markets: market_steps::Markets,
    /// Population steps.
    populations: population_steps::Populations,
    /// Module property and cargo steps.
    cargo: cargo_steps::Cargo,
    /// Vessel class and preset steps.
    presets: preset_steps::Presets,
    /// Steps of the thrust commanded by hand.
    thrust: thrust_steps::Thrust,
    /// Propulsion command steps.
    propulsion: kernel::Propulsion,
    propulsion_result: Option<Result<(), kernel::PropulsionError>>,
    /// Distress call steps.
    distress: distress_steps::Distress,
    /// Dock and holding steps.
    docks: dock_steps::Docks,
    payment: delivery_payment_steps::Payment,
    /// Deck graph steps.
    deck: graph_steps::Deck,
    cabin: cabin_steps::Cabin,
}

/// Result of a query step: what the kernel returned, views or a refusal.
#[derive(Debug)]
enum QueryResult {
    Logbook {
        logbook: Option<EntityId>,
        result: Result<kernel::LogbookView, kernel::QueryRefusal>,
    },
    Position(Result<kernel::PositionView, kernel::QueryRefusal>),
    Distance(Result<i64, kernel::SpaceError>),
    Travel(Result<kernel::TravelEstimate, kernel::SpaceError>),
    Property(Result<i64, kernel::CargoError>),
    Affordable(Result<i64, kernel::CreditError>),
    Fuel(Result<i64, kernel::FlightError>),
    VesselPosition(Result<kernel::OrbitalPoint, kernel::FlightError>),
}

impl Default for KernelWorld {
    fn default() -> Self {
        KernelWorld {
            kernel: Kernel::new("r1"),
            catalog_loaded: false,
            ids: BTreeMap::new(),
            next_id: 1,
            tick: 100,
            cause_id: None,
            vessel: None,
            original_of: BTreeMap::new(),
            entries_before: 0,
            rejection: None,
            accepted: None,
            query: None,
            facts_before_query: 0,
            mine: None,
            mine_refusal: None,
            stock_before: 0,
            reserve_before: 0,
            parts_before: 0,
            anchored: None,
            rules: rules::Rules::default(),
            markets: market_steps::Markets::default(),
            populations: population_steps::Populations::default(),
            cargo: cargo_steps::Cargo::default(),
            presets: preset_steps::Presets::default(),
            thrust: thrust_steps::Thrust::default(),
            propulsion: kernel::Propulsion::new(),
            propulsion_result: None,
            distress: distress_steps::Distress::default(),
            docks: dock_steps::Docks::default(),
            payment: delivery_payment_steps::Payment::default(),
            deck: graph_steps::Deck::default(),
            cabin: cabin_steps::Cabin::default(),
        }
    }
}

impl KernelWorld {
    fn id_of(&mut self, name: &str) -> EntityId {
        if let Some(id) = self.ids.get(name) {
            return *id;
        }
        let id = EntityId(self.next_id);
        self.next_id += 1;
        self.ids.insert(name.to_string(), id);
        id
    }

    fn fresh_id(&mut self) -> EntityId {
        let id = EntityId(self.next_id);
        self.next_id += 1;
        id
    }

    /// Records the definition facts behind the scenes, once, before the
    /// first creation fact (the scenarios never mention them).
    fn ensure_catalog(&mut self) {
        if !self.catalog_loaded {
            common::record_catalog(&mut self.kernel, self.tick);
            self.catalog_loaded = true;
        }
    }

    fn known_id(&self, name: &str) -> EntityId {
        *self
            .ids
            .get(name)
            .unwrap_or_else(|| panic!("unknown name {name}"))
    }
}

/// Validates the serialized payload of `fact` against
/// `schemas/facts/<type>.v<version>.schema.json` (JSON Schema 2020-12).
/// No schema file for this fact type: nothing to check.
fn assert_conforms_to_schema(fact: &kernel::Fact) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../schemas/facts/{}.v{}.schema.json",
        fact.fact_type(),
        fact.payload().type_version()
    ));
    let Ok(text) = std::fs::read_to_string(&path) else {
        return;
    };
    let schema: serde_json::Value = serde_json::from_str(&text).expect("schema is not JSON");
    let validator = jsonschema::draft202012::new(&schema).expect("invalid schema");
    let instance = serde_json::to_value(fact.payload()).expect("payload not serializable");
    let errors: Vec<String> = validator
        .iter_errors(&instance)
        .map(|error| format!("{error} (at {})", error.instance_path()))
        .collect();
    assert!(
        errors.is_empty(),
        "fact {} does not conform to {}: {errors:?}\npayload: {instance}",
        fact.id(),
        path.display()
    );
}

#[given(expr = "le vaisseau {string} avec son capitaine {string} et son robot {string}")]
fn vessel_with_captain_and_robot(
    world: &mut KernelWorld,
    vessel: String,
    captain: String,
    robot: String,
) {
    // Creation facts, in the validated order: place, character, vessel
    // (moored there, owned by the character), logbook (original in the
    // vessel), robot (serving that logbook). Names are test-side only.
    world.ensure_catalog();
    let reason = common::reason;
    let base = world.id_of("B1");
    let character = world.id_of(&captain);
    let vessel_id = world.id_of(&vessel);
    let vessel_place = world.id_of(&format!("{vessel} (lieu)"));
    let logbook = world.id_of(&format!("journal de {captain}"));
    let robot_id = world.id_of(&robot);
    let port = world.id_of(&format!("{robot} (prise)"));
    let systems = common::systems(|| world.fresh_id());
    let facts = [
        FactPayload::PlaceCreationCompleted {
            place: base,
            enclosing_place: None,
            name: Some("B1".to_string()),
            reason: reason(),
            docks: None,
        },
        FactPayload::CharacterCreationCompleted {
            character,
            name: "Name".to_string(),
            place: base,
            reason: reason(),
        },
        FactPayload::PlaceCreationCompleted {
            place: vessel_place,
            enclosing_place: None,
            name: None,
            reason: reason(),
            docks: None,
        },
        FactPayload::VesselRegistrationCompleted {
            vessel: vessel_id,
            owner: Owner::Character(character),
            vessel_class: common::vessel_class().0,
            place: vessel_place,
            moored_at: base,
            permanent_identity: format!("PI-{}", vessel_id.0),
            name: vessel.clone(),
            flag: "reference_flag".to_string(),
            systems,
            categories: common::vessel_class().1,
            modules: Vec::new(),
            reason: reason(),
            dock: None,
        },
        FactPayload::LogbookCreationCompleted {
            logbook,
            rights_holder: character,
            original_vessel: vessel_id,
            reason: reason(),
        },
        FactPayload::RobotCreationCompleted {
            robot: robot_id,
            logbook,
            place: vessel_place,
            interface_port: port,
            interface_type: common::interface_type(),
            model_version: common::model_version().0,
            reason: reason(),
        },
    ];
    for fact in facts {
        world
            .kernel
            .record_world_fact(world.tick, fact)
            .expect("the creation fact must be accepted");
    }
}

impl KernelWorld {
    fn record(&mut self, payload: FactPayload) {
        self.kernel
            .record_world_fact(self.tick, payload)
            .expect("the fact must be accepted");
    }

    /// The reference base "B1", created once.
    fn ensure_base(&mut self) -> EntityId {
        self.ensure_catalog();
        let fresh = !self.ids.contains_key("B1");
        let base = self.id_of("B1");
        if fresh {
            self.record(FactPayload::PlaceCreationCompleted {
                place: base,
                enclosing_place: None,
                name: Some("B1".to_string()),
                reason: common::reason(),
                docks: None,
            });
        }
        base
    }

    /// A character at the base, created once.
    fn ensure_character(&mut self, name: &str) -> EntityId {
        let base = self.ensure_base();
        let fresh = !self.ids.contains_key(name);
        let character = self.id_of(name);
        if fresh {
            self.record(FactPayload::CharacterCreationCompleted {
                character,
                name: name.to_string(),
                place: base,
                reason: common::reason(),
            });
        }
        character
    }
}

/// Step A: a registered vessel (its place is created first, then cited). Its owner is an
/// anonymous character, since the scenario names none.
#[given(expr = "le vaisseau {string}")]
fn registered_vessel(world: &mut KernelWorld, vessel: String) {
    let base = world.ensure_base();
    let owner = world.ensure_character(&format!("propriétaire de {vessel}"));
    let vessel_id = world.id_of(&vessel);
    let vessel_place = world.id_of(&format!("{vessel} (lieu)"));
    let systems = common::systems(|| world.fresh_id());
    world.record(FactPayload::PlaceCreationCompleted {
        place: vessel_place,
        enclosing_place: None,
        name: None,
        reason: common::reason(),
        docks: None,
    });
    world.record(FactPayload::VesselRegistrationCompleted {
        vessel: vessel_id,
        owner: Owner::Character(owner),
        vessel_class: common::vessel_class().0,
        place: vessel_place,
        moored_at: base,
        permanent_identity: format!("PI-{}", vessel_id.0),
        name: vessel,
        flag: "reference_flag".to_string(),
        systems,
        categories: common::vessel_class().1,
        modules: Vec::new(),
        reason: common::reason(),
        dock: None,
    });
}

/// Step B: the logbook of a holder, its original placed in a vessel.
#[given(expr = "le journal de {string}, dont l'original est dans {string}")]
fn logbook_of(world: &mut KernelWorld, holder: String, vessel: String) {
    let rights_holder = world.ensure_character(&holder);
    let original_vessel = world.known_id(&vessel);
    let logbook = world.id_of(&format!("journal de {holder}"));
    world.record(FactPayload::LogbookCreationCompleted {
        logbook,
        rights_holder,
        original_vessel,
        reason: common::reason(),
    });
    world.original_of.insert(holder, vessel);
}

/// Step C: a robot serving the logbook of a holder, in the vessel that
/// holds the original.
#[given(expr = "le robot {string}, qui sert le journal de {string}")]
fn robot_serving(world: &mut KernelWorld, robot: String, holder: String) {
    let vessel = world
        .original_of
        .get(&holder)
        .unwrap_or_else(|| panic!("no logbook for {holder}"))
        .clone();
    let logbook = world.known_id(&format!("journal de {holder}"));
    let place = world.known_id(&format!("{vessel} (lieu)"));
    let robot_id = world.id_of(&robot);
    let port = world.id_of(&format!("{robot} (prise)"));
    world.record(FactPayload::RobotCreationCompleted {
        robot: robot_id,
        logbook,
        place,
        interface_port: port,
        interface_type: common::interface_type(),
        model_version: common::model_version().0,
        reason: common::reason(),
    });
}

/// A fact of the world, recorded by the world engine (never by an actor).
/// The robot of the vessel then reacts by its protocol.
#[when(expr = "le fait {string} est enregistré pour {string}")]
fn world_fact_is_recorded(world: &mut KernelWorld, fact_type: String, vessel: String) {
    assert_eq!(
        fact_type, "vessel.departure.occurred",
        "unsupported fact type"
    );
    let vessel = world.known_id(&vessel);
    let payload = FactPayload::VesselDepartureOccurred {
        vessel,
        base: "B1".to_string(),
    };
    let fact = world
        .kernel
        .record_world_fact(world.tick, payload)
        .expect("the world fact must be recorded");
    world.cause_id = Some(fact.id().to_string());
    world.vessel = Some(vessel);
}

/// The departure of a vessel, with the base and the tick it carries.
#[when(expr = "le fait {string} est enregistré pour {string}, depuis {string}, au tick {int}")]
fn departure_is_recorded(
    world: &mut KernelWorld,
    fact_type: String,
    vessel: String,
    base: String,
    tick: u64,
) {
    assert_eq!(
        fact_type, "vessel.departure.occurred",
        "unsupported fact type"
    );
    let vessel = world.known_id(&vessel);
    world.tick = tick;
    let fact = world
        .kernel
        .record_world_fact(tick, FactPayload::VesselDepartureOccurred { vessel, base })
        .expect("the world fact must be recorded");
    world.cause_id = Some(fact.id().to_string());
    world.vessel = Some(vessel);
}

/// A world fact that the robot protocol does not designate: the creation of
/// a place (the protocol designates `vessel.departure.occurred` only).
#[when(expr = "le fait {string} est enregistré pour le lieu {string}")]
fn place_fact_is_recorded(world: &mut KernelWorld, fact_type: String, place: String) {
    assert_eq!(
        fact_type, "place.creation.completed",
        "unsupported fact type"
    );
    let vessel = world
        .vessel_of_first_logbook()
        .expect("a logbook must exist before");
    let logbook = world
        .kernel
        .logbook_of_vessel(vessel)
        .expect("no logbook in the vessel");
    world.entries_before = world.kernel.logbook_entries(logbook).count();
    let place_id = world.id_of(&place);
    let fact = world
        .kernel
        .record_world_fact(
            world.tick,
            FactPayload::PlaceCreationCompleted {
                place: place_id,
                enclosing_place: None,
                name: None,
                reason: common::reason(),
                docks: None,
            },
        )
        .expect("the world fact must be recorded");
    world.cause_id = Some(fact.id().to_string());
    world.vessel = Some(vessel);
}

impl KernelWorld {
    fn vessel_of_first_logbook(&self) -> Option<EntityId> {
        let vessel = self.original_of.values().next()?;
        self.ids.get(vessel).copied()
    }

    /// The fact the departure caused: the entry of the robot.
    fn caused_entry(&self) -> &kernel::Fact {
        if self.accepted.is_some() {
            return self.accepted_fact();
        }
        let cause = self.cause_id.as_deref().expect("no world fact recorded");
        self.kernel
            .fact_log()
            .iter()
            .find(|f| f.causation() == Some(cause))
            .expect("no fact caused by the departure")
    }

    /// Message identifier and parameters of the robot form of the entry.
    fn robot_form(&self) -> (&str, &BTreeMap<String, String>) {
        let FactPayload::LogbookEntryRecorded { content, .. } = self.caused_entry().payload()
        else {
            panic!("not a logbook entry");
        };
        let EntryContent::Robot { message_id, params } = content else {
            panic!("a robot writes the robot form");
        };
        (message_id.as_str(), params)
    }
}

/// Step F1: a character created at the place of a vessel (aboard).
#[given(expr = "{string} se trouve dans {string}")]
fn character_in_vessel(world: &mut KernelWorld, name: String, vessel: String) {
    let place = world.known_id(&format!("{vessel} (lieu)"));
    let character = world.id_of(&name);
    world.record(FactPayload::CharacterCreationCompleted {
        character,
        name: name.clone(),
        place,
        reason: common::reason(),
    });
}

/// Step F3: a character at a base place. Until the movement facts exist,
/// "se trouve à" is realised by the creation place.
#[given(expr = "{string} se trouve à {string}")]
fn character_at_base(world: &mut KernelWorld, name: String, base: String) {
    let place = if base == "B1" {
        world.ensure_base()
    } else {
        world.known_id(&base)
    };
    let character = world.id_of(&name);
    world.record(FactPayload::CharacterCreationCompleted {
        character,
        name: name.clone(),
        place,
        reason: common::reason(),
    });
}

fn add_entry(
    world: &mut KernelWorld,
    author: &str,
    holder: &str,
    category: String,
    claimed: String,
    params: &[(String, String)],
) {
    let logbook = world.known_id(&format!("journal de {holder}"));
    let author_id = world.known_id(author);
    // The scenario names entities ("Aube"); the claim carries identifiers
    // where the schema of the claimed type wants an entity, texts elsewhere.
    let expected = common::claim_params(&claimed);
    let params: ClaimParams = params
        .iter()
        .map(|(name, value)| {
            let wants_entity = expected
                .iter()
                .any(|p| &p.name == name && matches!(p.kind, ParamKind::Entity(_)));
            let value = match world.ids.get(value) {
                Some(id) if wants_entity => ClaimValue::Entity(*id),
                _ => ClaimValue::Text(value.clone()),
            };
            (name.clone(), value)
        })
        .collect();
    world.entries_before = world.kernel.logbook_entries(logbook).count();
    let vessel_name = world.original_of.get(holder).cloned();
    world.vessel = vessel_name.map(|name| world.known_id(&name));
    world.tick += 1;
    let intent = Intent {
        intent_id: format!("intent-{}", world.tick),
        character: author_id,
        session_character: author_id,
        body: IntentBody::LogbookEntryAdd {
            logbook,
            category,
            claim: Claim {
                claim_type: claimed,
                params,
            },
        },
    };
    match world.kernel.submit_intent(world.tick, &intent) {
        Ok(fact) => {
            world.accepted = Some((intent.intent_id.clone(), fact.id().to_string()));
            world.rejection = None;
        }
        Err(rejection) => {
            world.rejection = Some(rejection.reason());
            world.accepted = None;
        }
    }
}

#[when(expr = "{string} ajoute à son journal une entrée de catégorie {string} affirmant {string}")]
fn add_to_own_logbook(world: &mut KernelWorld, author: String, category: String, claimed: String) {
    add_entry(world, &author, &author.clone(), category, claimed, &[]);
}

#[when(
    expr = "{string} ajoute à son journal une entrée de catégorie {string} affirmant {string} avec le paramètre {string} valant {string}"
)]
fn add_to_own_logbook_one_param(
    world: &mut KernelWorld,
    author: String,
    category: String,
    claimed: String,
    name: String,
    value: String,
) {
    add_entry(
        world,
        &author,
        &author.clone(),
        category,
        claimed,
        &[(name, value)],
    );
}

#[when(
    expr = "{string} ajoute à son journal une entrée de catégorie {string} affirmant {string} avec les paramètres {string} valant {string} et {string} valant {string}"
)]
#[allow(clippy::too_many_arguments)]
fn add_to_own_logbook_two_params(
    world: &mut KernelWorld,
    author: String,
    category: String,
    claimed: String,
    n1: String,
    v1: String,
    n2: String,
    v2: String,
) {
    add_entry(
        world,
        &author,
        &author.clone(),
        category,
        claimed,
        &[(n1, v1), (n2, v2)],
    );
}

#[when(
    expr = "{string} ajoute au journal de {string} une entrée de catégorie {string} affirmant {string} avec les paramètres {string} valant {string} et {string} valant {string}"
)]
#[allow(clippy::too_many_arguments)]
fn add_to_other_logbook_two_params(
    world: &mut KernelWorld,
    author: String,
    holder: String,
    category: String,
    claimed: String,
    n1: String,
    v1: String,
    n2: String,
    v2: String,
) {
    add_entry(
        world,
        &author,
        &holder,
        category,
        claimed,
        &[(n1, v1), (n2, v2)],
    );
}

impl KernelWorld {
    /// The fact the accepted intention produced.
    fn accepted_fact(&self) -> &kernel::Fact {
        let (intent_id, fact_id) = self.accepted.as_ref().expect("the intention was rejected");
        let fact = self
            .kernel
            .fact_log()
            .iter()
            .find(|f| f.id() == fact_id)
            .expect("fact not in the log");
        assert_eq!(fact.produced_by(), Some(intent_id.as_str()));
        fact
    }
}

#[then(expr = "l'intention est rejetée avec le motif {string}")]
fn intent_is_rejected(world: &mut KernelWorld, reason: String) {
    assert_eq!(world.rejection, Some(reason.as_str()));
}

#[then(expr = "l'entrée affirme le type {string}")]
fn entry_claims_type(world: &mut KernelWorld, claimed: String) {
    let FactPayload::LogbookEntryRecorded {
        content: EntryContent::Character { claim },
        ..
    } = world.accepted_fact().payload()
    else {
        panic!("not a character entry");
    };
    assert_eq!(claim.claim_type, claimed);
}

#[then(expr = "aucun fait {string} n'est enregistré")]
fn no_fact_of_type(world: &mut KernelWorld, fact_type: String) {
    assert!(
        world
            .kernel
            .fact_log()
            .iter()
            .all(|f| f.fact_type() != fact_type),
        "a fact {fact_type} was recorded"
    );
}

#[then(expr = "le fait {string} est émis avec l'auteur {string}")]
fn entry_emitted_by(world: &mut KernelWorld, fact_type: String, author: String) {
    let author = world.known_id(&author);
    let entry = world.caused_entry();
    assert_conforms_to_schema(entry);
    assert_eq!(entry.fact_type(), fact_type);
    assert_eq!(entry.executor(), Some(author));
    let FactPayload::LogbookEntryRecorded {
        logbook,
        author: actual,
        ..
    } = entry.payload()
    else {
        panic!("not a logbook entry");
    };
    assert_eq!(*actual, author);
    // The entry goes into the logbook whose original is in the vessel.
    let vessel = world.vessel.expect("no vessel recorded");
    assert_eq!(Some(*logbook), world.kernel.logbook_of_vessel(vessel));
}

#[then(expr = "la catégorie de l'entrée est {string}")]
fn entry_category_is(world: &mut KernelWorld, category: String) {
    let FactPayload::LogbookEntryRecorded {
        category: actual, ..
    } = world.caused_entry().payload()
    else {
        panic!("not a logbook entry");
    };
    assert_eq!(actual, &category);
}

#[then(expr = "le message de l'entrée est {string}")]
fn entry_message_is(world: &mut KernelWorld, message: String) {
    assert_eq!(world.robot_form().0, message.as_str());
}

#[then(expr = "le paramètre {string} de l'entrée vaut {string}")]
fn entry_text_param_is(world: &mut KernelWorld, name: String, value: String) {
    assert_eq!(
        world.robot_form().1.get(&name).map(String::as_str),
        Some(value.as_str())
    );
}

#[then(expr = "le paramètre {string} de l'entrée vaut {int}")]
fn entry_number_param_is(world: &mut KernelWorld, name: String, value: u64) {
    assert_eq!(
        world.robot_form().1.get(&name).map(String::as_str),
        Some(value.to_string().as_str())
    );
}

#[then("l'entrée a pour cause le fait de décollage")]
fn entry_is_caused_by_the_departure(world: &mut KernelWorld) {
    let cause = world.cause_id.clone().expect("no departure recorded");
    let departure = world
        .kernel
        .fact_log()
        .iter()
        .find(|f| f.id() == cause)
        .expect("departure not in the log");
    assert_eq!(departure.fact_type(), "vessel.departure.occurred");
    assert_eq!(world.caused_entry().causation(), Some(cause.as_str()));
}

#[then(expr = "le fait {string} est bien enregistré")]
fn fact_is_recorded(world: &mut KernelWorld, fact_type: String) {
    let cause = world.cause_id.clone().expect("no world fact recorded");
    let fact = world
        .kernel
        .fact_log()
        .iter()
        .find(|f| f.id() == cause)
        .expect("the fact is not in the log");
    assert_eq!(fact.fact_type(), fact_type);
}

#[then(expr = "le journal de {string} ne reçoit aucune nouvelle entrée")]
fn logbook_receives_nothing(world: &mut KernelWorld, holder: String) {
    let logbook = world.known_id(&format!("journal de {holder}"));
    assert_eq!(
        world.kernel.logbook_entries(logbook).count(),
        world.entries_before
    );
}

/// Setup: an entry written through the intention path by the holder (the vessel and a base as params).
#[given(expr = "une entrée de catégorie {string} affirmant {string} dans le journal de {string}")]
fn entry_in_logbook_of(world: &mut KernelWorld, category: String, claimed: String, holder: String) {
    let vessel = world
        .original_of
        .get(&holder)
        .cloned()
        .expect("logbook of the holder");
    add_entry(
        world,
        &holder,
        &holder,
        category,
        claimed,
        &[
            ("vessel".to_string(), vessel),
            ("base".to_string(), "B1".to_string()),
        ],
    );
    assert!(world.accepted.is_some(), "setup entry rejected");
}

impl KernelWorld {
    fn read(&mut self, reader: EntityId, logbook: Option<EntityId>) {
        self.facts_before_query = self.kernel.fact_log().len();
        let result = self.kernel.read_logbook(reader, logbook);
        self.query = Some(QueryResult::Logbook { logbook, result });
    }

    fn refusal(&self) -> Option<&'static str> {
        match self.query.as_ref().expect("no query made") {
            QueryResult::Logbook { result, .. } => result.as_ref().err().map(|r| r.reason()),
            QueryResult::Position(result) => result.as_ref().err().map(|r| r.reason()),
            QueryResult::Distance(result) => result.as_ref().err().map(|r| r.code()),
            QueryResult::Travel(result) => result.as_ref().err().map(|r| r.code()),
            QueryResult::Property(result) => result.as_ref().err().map(|r| r.code()),
            QueryResult::Affordable(result) => result.as_ref().err().map(|r| r.code()),
            QueryResult::Fuel(result) => result.as_ref().err().map(|r| r.code()),
            QueryResult::VesselPosition(result) => result.as_ref().err().map(|r| r.code()),
        }
    }
}

#[when(expr = "{string} lit son journal")]
fn reads_own_logbook(world: &mut KernelWorld, reader: String) {
    let reader = world.known_id(&reader);
    world.read(reader, None);
}

#[when(expr = "{string} lit le journal de {string}")]
fn reads_logbook_of(world: &mut KernelWorld, reader: String, holder: String) {
    let reader = world.known_id(&reader);
    let logbook = world.known_id(&format!("journal de {holder}"));
    world.read(reader, Some(logbook));
}

#[when(expr = "{string} lit le journal numéro {int}")]
fn reads_logbook_number(world: &mut KernelWorld, reader: String, number: u64) {
    let reader = world.known_id(&reader);
    world.read(reader, Some(EntityId(number)));
}

#[when(expr = "{string} demande où {word} se trouve")]
fn asks_where(world: &mut KernelWorld, character: String, _pronoun: String) {
    let character = world.known_id(&character);
    world.facts_before_query = world.kernel.fact_log().len();
    world.query = Some(QueryResult::Position(world.kernel.where_am_i(character)));
}

#[when(expr = "le personnage numéro {int} demande où il se trouve")]
fn unknown_character_asks_where(world: &mut KernelWorld, number: u64) {
    world.facts_before_query = world.kernel.fact_log().len();
    let result = world.kernel.where_am_i(EntityId(number));
    world.query = Some(QueryResult::Position(result));
}

#[then(expr = "la requête est refusée avec le motif {string}")]
fn query_is_refused(world: &mut KernelWorld, reason: String) {
    assert_eq!(world.refusal(), Some(reason.as_str()));
}

#[then("la requête retourne l'intégralité des entrées du journal")]
fn query_returns_all_entries(world: &mut KernelWorld) {
    let Some(QueryResult::Logbook { logbook, result }) = world.query.as_ref() else {
        panic!("not a logbook query");
    };
    let view = result.as_ref().expect("the query was refused");
    // The reader named no logbook: it is the only one of the scenario.
    let logbook = logbook.unwrap_or_else(|| {
        world
            .kernel
            .fact_log()
            .iter()
            .find_map(|f| match f.payload() {
                FactPayload::LogbookCreationCompleted { logbook, .. } => Some(*logbook),
                _ => None,
            })
            .expect("a logbook")
    });
    let stored = world.kernel.logbook_entries(logbook).count();
    assert!(stored > 0, "the scenario has no entry to read");
    assert_eq!(view.entries.len(), stored);
}

#[then(expr = "la requête retourne le lieu de {string}")]
fn query_returns_place_of(world: &mut KernelWorld, vessel: String) {
    let place = world.known_id(&format!("{vessel} (lieu)"));
    assert!(matches!(world.query, Some(QueryResult::Position(Ok(ref p))) if p.place == place));
}

#[then(expr = "la requête retourne le lieu {string}")]
fn query_returns_place(world: &mut KernelWorld, name: String) {
    let place = world.known_id(&name);
    assert!(matches!(world.query, Some(QueryResult::Position(Ok(ref p))) if p.place == place));
}

#[then("aucun fait n'est émis")]
fn no_fact_is_emitted(world: &mut KernelWorld) {
    assert_eq!(world.kernel.fact_log().len(), world.facts_before_query);
}

// ---------- production_mine.feature (identifiers come from the catalogue facts) ----------

const MS_PER_HOUR: i64 = 3_600_000;
const MS_PER_DAY: i64 = 24 * MS_PER_HOUR;

/// The mine of the test catalogue on the real S-class asteroid, with the
/// provisional parts source. Nothing of the world is named here: the
/// identifiers are read from the definition facts.
fn catalogue_mine(world: &mut KernelWorld) {
    world.ensure_catalog();
    let defs = common::definitions();
    let asteroid = defs
        .iter()
        .find_map(|p| match p {
            FactPayload::AsteroidDefined {
                asteroid,
                spectral_class,
                ..
            } if spectral_class == "S" => Some(asteroid.clone()),
            _ => None,
        })
        .expect("an S-class asteroid is defined");
    let mine_model = defs
        .iter()
        .find_map(|p| match p {
            FactPayload::MineModelDefined { mine_model, .. } => Some(mine_model.clone()),
            _ => None,
        })
        .expect("a mine model is defined");
    let parts = defs
        .iter()
        .find_map(|p| match p {
            FactPayload::PartsSourceDefined { parts_source, .. } => Some(parts_source.clone()),
            _ => None,
        })
        .expect("a parts source is defined");
    let spec = world
        .kernel
        .mine_spec(&mine_model, &asteroid, &parts)
        .expect("the catalogue describes the mine");
    let state = MineState::new(&spec);
    world.mine = Some((spec, state));
}

fn mine(world: &mut KernelWorld) -> &mut (MineSpec, MineState) {
    world.mine.as_mut().expect("the mine is set up")
}

#[given("un astéroïde réel de classe S")]
fn real_s_class_asteroid(world: &mut KernelWorld) {
    catalogue_mine(world);
}

#[given("une mine équipée d'une foreuse dont le modèle vient du catalogue")]
fn mine_with_catalogue_drill(world: &mut KernelWorld) {
    assert!(world.mine.is_some(), "the asteroid step comes first");
}

#[given("un stock sur place de capacité maximale de 60 jours de production")]
fn stock_of_sixty_days(world: &mut KernelWorld) {
    let (spec, _) = mine(world);
    assert_eq!(spec.stock_days, 60, "catalogue: stock capacity in days");
}

#[given("un stock plein")]
fn full_stock(world: &mut KernelWorld) {
    let (spec, state) = mine(world);
    let spec = spec.clone();
    // Long enough to fill the stock whatever the yield.
    state
        .advance(&spec, (spec.stock_days as i64 + 1) * MS_PER_DAY)
        .expect("positive duration");
    assert_eq!(state.stock_g, spec.stock_capacity_g());
}

#[given("une foreuse en panne")]
fn broken_drill(world: &mut KernelWorld) {
    mine(world).1.break_down();
}

#[given("des pièces fournies par la source provisoire")]
fn provisional_parts(world: &mut KernelWorld) {
    let (spec, state) = mine(world);
    assert_eq!(state.parts_lots, spec.initial_parts_lots);
    assert!(state.parts_lots >= spec.parts_per_repair);
}

#[given("une source provisoire sans pièce")]
fn provisional_source_empty(world: &mut KernelWorld) {
    mine(world).1.parts_lots = 0;
}

fn run_mine(world: &mut KernelWorld, duration_ms: i64) {
    let (spec, state) = world.mine.as_mut().expect("the mine is set up");
    world.stock_before = state.stock_g;
    world.reserve_before = state.reserve_g;
    world.parts_before = state.parts_lots;
    world.mine_refusal = match state.advance(spec, duration_ms) {
        Ok(()) => None,
        Err(kernel::MineError::NegativeDuration) => Some("durée négative".to_string()),
    };
}

#[when(expr = "la foreuse fonctionne pendant {int} heures")]
fn drill_runs_hours(world: &mut KernelWorld, hours: i64) {
    run_mine(world, hours * MS_PER_HOUR);
}

#[when(expr = "la foreuse fonctionne pendant {int} jours")]
fn drill_runs_days(world: &mut KernelWorld, days: i64) {
    run_mine(world, days * MS_PER_DAY);
}

#[when(expr = "la foreuse devrait produire pendant {int} heures")]
fn drill_should_produce(world: &mut KernelWorld, hours: i64) {
    run_mine(world, hours * MS_PER_HOUR);
}

#[when(expr = "{int} heures du monde se sont écoulées")]
fn world_hours_elapsed(world: &mut KernelWorld, hours: i64) {
    run_mine(world, hours * MS_PER_HOUR);
}

#[then(expr = "le stock est égal à {int} fois le rendement horaire du modèle de foreuse")]
fn stock_follows_yield(world: &mut KernelWorld, hours: u64) {
    let (spec, state) = mine(world);
    assert_eq!(state.stock_g, hours * spec.yield_g_per_h);
}

#[then("la réserve de l'astéroïde a diminué du même poids")]
fn reserve_decreased_by_stock(world: &mut KernelWorld) {
    let (spec, state) = mine(world);
    assert_eq!(spec.reserve_g - state.reserve_g, state.stock_g);
    assert_eq!(
        state.reserve_g + state.stock_g + state.shipped_g,
        spec.reserve_g
    );
}

#[then(expr = "la requête de simulation est refusée avec le motif {string}")]
fn simulation_request_refused(world: &mut KernelWorld, reason: String) {
    assert_eq!(world.mine_refusal.as_deref(), Some(reason.as_str()));
    let before = world.stock_before;
    let (_, state) = mine(world);
    assert_eq!(state.stock_g, before, "a refusal changes nothing");
}

#[then("aucune production n'est ajoutée")]
fn nothing_produced(world: &mut KernelWorld) {
    let (stock, reserve) = (world.stock_before, world.reserve_before);
    assert_eq!(mine(world).1.stock_g, stock);
    assert_eq!(mine(world).1.reserve_g, reserve);
}

#[then("la foreuse est à l'arrêt pour stock plein")]
fn stopped_stock_full(world: &mut KernelWorld) {
    assert_eq!(mine(world).1.drill, kernel::DrillStatus::StoppedStockFull);
}

#[then("le stock est égal à sa capacité maximale")]
fn stock_at_capacity(world: &mut KernelWorld) {
    let (spec, state) = mine(world);
    assert_eq!(state.stock_g, spec.stock_capacity_g());
}

#[then("la foreuse fonctionne à nouveau")]
fn drill_working_again(world: &mut KernelWorld) {
    assert_eq!(mine(world).1.drill, kernel::DrillStatus::Working);
}

#[then("les pièces consommées sont retirées de la source")]
fn parts_removed(world: &mut KernelWorld) {
    let before = world.parts_before;
    let (spec, state) = mine(world);
    assert_eq!(before - state.parts_lots, spec.parts_per_repair);
}

#[then("la foreuse reste en panne : sans pièce, pas de réparation")]
fn still_broken_without_parts(world: &mut KernelWorld) {
    assert!(matches!(
        mine(world).1.drill,
        kernel::DrillStatus::Broken { .. }
    ));
    assert_eq!(mine(world).1.parts_lots, 0);
}

/// Names of the features whose world starts at tick 0.
const FROM_TIME_ZERO: [&str; 9] = [
    "Attente près d'un établissement et docks comptés",
    "Appels de détresse",
    "Dépannage",
    "Pilotage AUTO et MANUEL",
    "Propulsion longue portée",
    "Rendez-vous",
    "Reprise de vol et remorquage",
    "Service de ravitaillement",
    "Vol et carburant",
];

/// Features run by another harness: the genesis needs `starting_world` and `world`, whose
/// acceptance harness runs it (crates/world/tests/acceptance.rs).
const OTHER_HARNESSES: [&str; 10] = [
    "boucle-du-contrat.feature",
    "reception-et-paiement.feature",
    "conteneurs.feature",
    "manutention-et-chargement.feature",
    "comptoir_et_terminal_commercial.feature",
    "contractualisation.feature",
    "genese_du_monde.feature",
    "comptes_du_monde_de_depart.feature",
    "ravitaillement_du_monde_de_depart.feature",
    "quete-du-colis-personnel.feature",
];

/// Without `--tags`, the `@wip` rules are excluded so that `cargo test` is green;
/// `-- --tags '@wip'` measures the progress (docs/decisions/2026-11-22-workflow-gherkin.md, section 1).
#[tokio::main]
async fn main() {
    let mut cli = cucumber::cli::Opts::<_, _, _, cucumber::cli::Empty>::parsed();
    // The tag filter is applied here, with the files run by other harnesses left out: a
    // filter given to cucumber would replace the one below.
    let tags = cli.tags_filter.take().or_else(|| {
        cli.re_filter
            .is_none()
            .then(|| "not @wip".parse().expect("valid tag expression"))
    });
    KernelWorld::cucumber()
        // The flight, rendezvous, supply and distress examples count the world time from 0:
        // their first fact is at tick 0.
        .before(|feature, _, _, world| {
            if FROM_TIME_ZERO.contains(&feature.name.as_str()) {
                world.tick = 0;
            }
            Box::pin(async {})
        })
        .fail_on_skipped()
        .with_cli(cli)
        .filter_run_and_exit("tests/features", move |feature, rule, scenario| {
            let elsewhere = feature
                .path
                .as_ref()
                .and_then(|p| p.file_name())
                .is_some_and(|name| OTHER_HARNESSES.iter().any(|other| name == *other));
            !elsewhere
                && tags.as_ref().is_none_or(|tags| {
                    tags.eval(
                        feature
                            .tags
                            .iter()
                            .chain(rule.iter().flat_map(|r| &r.tags))
                            .chain(scenario.tags.iter()),
                    )
                })
        })
        .await;
}
