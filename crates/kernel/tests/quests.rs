//! Acceptance harness of the personal parcel quest
//! (`specs/noyau/quete-du-colis-personnel.md`, `tests/features/quete-du-colis-personnel.feature`).
//!
//! The world is two stations with a cohort each, a vessel moored at each one and the
//! characters aboard; the root of chance is chosen so that the publication draws fall
//! where the scenarios need them, and the harness checks it.

mod common;
mod market_support;
mod population_support;

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use cucumber::{World, given, then, when};
use kernel::{
    EntityId, FactPayload, Intent, IntentBody, ItemCapability, ItemId, ItemLocation, ItemTypeId,
    JournalHeader, Kernel, LedgerDirection, Owner, QuestRequest, QuestStage, RoomOf,
};

const TICKS_PER_DAY: u64 = 1_440;
const TEMPLATE: u64 = 1;
const PARCEL_TYPE: u64 = 1;
/// One offer at most per station, so that the scenarios follow a single request.
const MAX_OFFERS: u32 = 1;
const HALL_MODULE: u32 = 1;
const LAYOUT: &str = r#"{"public_hall":1,"modules":[{"id":1,"rect":[0,0,10000,10000]}]}"#;

const CERES: EntityId = EntityId(10);
const CERES_COHORT: EntityId = EntityId(11);
const VESTA: EntityId = EntityId(20);
const VESTA_COHORT: EntityId = EntityId(21);
const AUTHORITY: EntityId = EntityId(30);
const CERES_VESSEL_PLACE: EntityId = EntityId(40);
const CERES_VESSEL: EntityId = EntityId(41);
const VESTA_VESSEL_PLACE: EntityId = EntityId(50);
const VESTA_VESSEL: EntityId = EntityId(51);
const PLAYER: EntityId = EntityId(60);
const OTHER: EntityId = EntityId(61);
const SHOOTER: EntityId = EntityId(62);
const OWNER: EntityId = EntityId(63);
/// The weapon the shooter carries: a hit needs one (capacites-des-objets).
const WEAPON_TYPE: ItemTypeId = ItemTypeId(900);
const WEAPON: ItemId = ItemId(9_000);
const CATEGORY: i64 = 1;
const ROOM: &str = "corridor";

/// The root of chance and the periods it gives: Cérès publishes at `first`, as soon as the
/// world starts (the tick after the definitions), and draws again at `next`.
#[derive(Clone, Copy, Debug)]
struct Root {
    seed: u64,
    first: u64,
    next: u64,
}

fn root() -> Root {
    Root {
        seed: 1,
        first: 0,
        next: 1,
    }
}

#[derive(Debug, Default, World)]
pub struct QuestWorld {
    template: Option<String>,
    delay_days: u64,
    validity_days: u64,
    items: BTreeMap<String, u64>,
    stations: BTreeMap<String, EntityId>,
    headcount: i64,
    kernel: Option<Kernel>,
    twins: Vec<Kernel>,
    root: Option<Root>,
    tick: u64,
    request: Option<EntityId>,
    published_at: u64,
    accepted_at: u64,
    refusal: Option<String>,
}

impl QuestWorld {
    fn kernel(&mut self) -> &mut Kernel {
        if self.kernel.is_none() {
            let kernel = self.build();
            self.kernel = Some(kernel);
        }
        self.kernel.as_mut().expect("built")
    }

    fn root(&mut self) -> Root {
        *self.root.get_or_insert_with(root)
    }

    fn definitions(&self) -> Vec<FactPayload> {
        let reason = common::reason();
        let mut facts = common::definitions();
        facts.push(FactPayload::PresenceConventionDefined {
            starting_genre: ROOM.into(),
            crew_only_genres: Vec::new(),
            reason: reason.clone(),
        });
        facts.push(FactPayload::WorldCreationReasonDefined {
            creation_reason: "test".into(),
            designation: "reason.test".into(),
            genesis_admitted: false,
            reason: kernel::BOOTSTRAP_REASON.into(),
        });
        facts.push(market_support::ledger_reason(
            population_support::INITIAL,
            LedgerDirection::Creation,
        ));
        facts.push(population_support::convention());
        for id in self.items.values() {
            facts.push(FactPayload::PersonalItemTypeDefined {
                item_type: ItemTypeId(*id),
                equipable: false,
            });
        }
        facts.push(FactPayload::PersonalItemTypeDefined {
            item_type: WEAPON_TYPE,
            equipable: false,
        });
        facts.push(FactPayload::PersonalItemCapabilityDefined {
            item_type: WEAPON_TYPE,
            capability: ItemCapability::Shoot { damage: 1 },
        });
        let texts = [
            "offered",
            "accepted",
            "delivered",
            "refused",
            "expired",
            "failed",
        ]
        .into_iter()
        .map(|step| {
            let template = self.template.as_deref().expect("a template");
            (step.to_string(), format!("quest.{template}.{step}"))
        })
        .collect();
        facts.push(FactPayload::InhabitantNamesDefined {
            given_names: vec!["Ada".to_string(), "Noor".to_string()],
            family_names: vec!["Okafor".to_string()],
        });
        facts.push(FactPayload::QuestTemplateDefined {
            template: TEMPLATE,
            parcel_type: Some(ItemTypeId(PARCEL_TYPE)),
            reply_type: None,
            wanted: Vec::new(),
            hunt: false,
            smuggling: false,
            sums: Vec::new(),
            rewards: self
                .items
                .values()
                .filter(|id| **id != PARCEL_TYPE)
                .map(|id| ItemTypeId(*id))
                .collect(),
            period_ticks: TICKS_PER_DAY,
            max_offers: MAX_OFFERS,
            validity_ticks: self.validity_days * TICKS_PER_DAY,
            delay_ticks: self.delay_days * TICKS_PER_DAY,
            texts,
        });
        facts
    }

    fn objects(&self) -> Vec<FactPayload> {
        let reason = common::reason();
        let station = |place, name: &str| FactPayload::PlaceCreationCompleted {
            place,
            enclosing_place: None,
            name: Some(name.into()),
            docks: Some(1),
            reason: reason.clone(),
        };
        let place = |place| FactPayload::PlaceCreationCompleted {
            place,
            enclosing_place: None,
            name: None,
            docks: None,
            reason: reason.clone(),
        };
        let character = |character, place| FactPayload::CharacterCreationCompleted {
            character,
            name: "Name".into(),
            place,
            reason: reason.clone(),
        };
        let mut next = 100;
        let mut vessel =
            |vessel, place, moored_at, identity: &str| FactPayload::VesselRegistrationCompleted {
                vessel,
                owner: Owner::Character(OWNER),
                vessel_class: common::vessel_class().0,
                place,
                moored_at,
                dock: Some(1),
                permanent_identity: identity.into(),
                name: identity.into(),
                flag: "reference_flag".into(),
                categories: common::vessel_class().1,
                systems: common::systems(|| {
                    next += 1;
                    EntityId(next)
                }),
                modules: Vec::new(),
                reason: reason.clone(),
            };
        let name = |id| {
            self.stations
                .iter()
                .find(|(_, station)| **station == id)
                .map(|(name, _)| name.clone())
                .expect("a named station")
        };
        let crew = |vessel, character| FactPayload::VesselCrewMemberAssigned {
            vessel,
            character,
            role: None,
            reason: reason.clone(),
        };
        let organization = population_support::ORGANIZATION;
        vec![
            station(CERES, &name(CERES)),
            station(VESTA, &name(VESTA)),
            population_support::organization(AUTHORITY.0, organization),
            population_support::authority(CERES.0, organization),
            population_support::authority(VESTA.0, organization),
            population_support::category(CATEGORY, organization),
            FactPayload::CohortDeclared {
                cohort: CERES_COHORT,
                station: CERES,
                category: CATEGORY,
                headcount: self.headcount,
            },
            FactPayload::CohortDeclared {
                cohort: VESTA_COHORT,
                station: VESTA,
                category: CATEGORY,
                headcount: self.headcount,
            },
            place(CERES_VESSEL_PLACE),
            place(VESTA_VESSEL_PLACE),
            character(OWNER, CERES),
            vessel(CERES_VESSEL, CERES_VESSEL_PLACE, CERES, "PI-1"),
            vessel(VESTA_VESSEL, VESTA_VESSEL_PLACE, VESTA, "PI-2"),
            character(PLAYER, CERES_VESSEL_PLACE),
            character(OTHER, CERES_VESSEL_PLACE),
            character(SHOOTER, VESTA_VESSEL_PLACE),
            crew(CERES_VESSEL, PLAYER),
            crew(CERES_VESSEL, OTHER),
            crew(VESTA_VESSEL, SHOOTER),
            FactPayload::PersonalItemInstanceDeclared {
                item: WEAPON,
                item_type: WEAPON_TYPE,
                owner: SHOOTER,
                location: ItemLocation::Carried(SHOOTER),
                quantity: 1,
            },
        ]
    }

    fn build(&mut self) -> Kernel {
        let seed = self.root().seed;
        let header = JournalHeader {
            seed,
            ..JournalHeader::UNSEEDED
        };
        let mut kernel = Kernel::with_header("r1", header);
        for fact in self.definitions() {
            kernel
                .record_world_fact(0, fact)
                .expect("a definition of the quest world");
        }
        let layouts = [CERES, VESTA]
            .into_iter()
            .map(|station| (station, "test-layout".to_string(), LAYOUT.to_string()))
            .collect();
        kernel
            .import_zero_state_with_layouts(
                self.objects(),
                kernel::Policies {
                    crew_max_hp: NonZeroU32::new(1),
                    ..Default::default()
                },
                layouts,
            )
            .expect("the zero state of the quest world");
        kernel
    }

    fn station(&self, name: &str) -> EntityId {
        *self.stations.get(name).expect("a known station")
    }

    fn request(&self) -> (EntityId, QuestRequest) {
        let id = self.request.expect("a request");
        let request = self
            .kernel
            .as_ref()
            .expect("built")
            .quests()
            .request(id)
            .expect("a recorded request")
            .clone();
        (id, request)
    }

    fn requests_at(&self, station: EntityId) -> Vec<EntityId> {
        self.kernel
            .as_ref()
            .expect("built")
            .quests()
            .requests()
            .filter(|(_, request)| request.station == station)
            .map(|(id, _)| id)
            .collect()
    }

    /// Advances to the first publication of Cérès and keeps its request.
    fn open_request(&mut self) {
        let tick = (self.root().first * TICKS_PER_DAY).max(1);
        self.kernel().advance_to(tick).expect("the world advances");
        self.tick = tick;
        self.published_at = tick;
        let requests = self.requests_at(CERES);
        assert_eq!(requests.len(), 1, "one request at Cérès");
        self.request = Some(requests[0]);
    }

    fn submit(&mut self, character: EntityId, body: IntentBody) -> Result<(), String> {
        self.tick += 1;
        let tick = self.tick;
        let intent = Intent {
            intent_id: format!("quest-{tick}"),
            character,
            session_character: character,
            body,
        };
        self.kernel()
            .submit_intent(tick, &intent)
            .map(|_| ())
            .map_err(|refusal| format!("{refusal:?}"))
    }

    /// Takes `character` aboard the vessel moored at `station`, then into its public hall.
    fn enter_hall(&mut self, character: EntityId, station: EntityId) {
        let vessel = if station == CERES {
            CERES_VESSEL
        } else {
            VESTA_VESSEL
        };
        let RoomOf::InRoom { vessel: at, room } = self.kernel().room_of(character) else {
            panic!("the character is aboard");
        };
        if at != vessel {
            self.tick += 1;
            let tick = self.tick;
            self.kernel()
                .record_world_fact(
                    tick,
                    FactPayload::CharacterRoomChanged {
                        character,
                        vessel,
                        from: room,
                        to: ROOM.into(),
                    },
                )
                .expect("the character changes vessel");
        }
        self.submit(
            character,
            IntentBody::StationPresence {
                module: HALL_MODULE,
                x_mm: 500,
                y_mm: 500,
                armed: false,
                present: true,
            },
        )
        .expect("the character enters the hall");
    }

    fn accept(&mut self, character: EntityId) -> Result<(), String> {
        let request = self.request.expect("a request").0;
        let result = self.submit(character, IntentBody::QuestAccept { request });
        if result.is_ok() {
            self.accepted_at = self.tick;
        }
        result
    }

    fn materialized(&self, individual: EntityId) -> Option<EntityId> {
        self.kernel
            .as_ref()
            .expect("built")
            .fact_log()
            .iter()
            .find_map(|fact| match fact.payload() {
                FactPayload::Declared(declared)
                    if declared.fact.name == "npc.individual.materialized"
                        && declared.fields.get("individual")
                            == i64::try_from(individual.0).ok().as_ref()
                        && declared.fields.contains_key("name_seed") =>
                {
                    declared
                        .fields
                        .get("station")
                        .and_then(|station| u64::try_from(*station).ok())
                        .map(EntityId)
                }
                _ => None,
            })
    }

    fn item_type(&self, name: &str) -> u64 {
        *self.items.get(name).expect("a known item type")
    }
}

fn quest_facts(kernel: &Kernel) -> Vec<(u64, FactPayload)> {
    kernel
        .fact_log()
        .iter()
        .filter(|fact| match fact.payload() {
            FactPayload::Declared(declared) => {
                declared.fact.name.starts_with("quest.")
                    || declared.fact.name == "npc.individual.materialized"
            }
            _ => false,
        })
        .map(|fact| (fact.tick(), fact.payload().clone()))
        .collect()
}

#[given(expr = "un gabarit de quête {string} avec un délai de livraison de {int} jours")]
fn template(world: &mut QuestWorld, name: String, days: u64) {
    world.template = Some(name);
    world.delay_days = days;
    world.items.insert("colis".into(), PARCEL_TYPE);
}

#[given(expr = "une validité de demande de {int} jours")]
fn validity(world: &mut QuestWorld, days: u64) {
    world.validity_days = days;
}

#[given(expr = "une récompense possible {string}")]
fn reward(world: &mut QuestWorld, name: String) {
    let id = world.items.len() as u64 + 1;
    world.items.insert(name, id);
}

#[given(expr = "deux stations {string} et {string} avec chacune une cohorte de {int} habitants")]
fn stations(world: &mut QuestWorld, first: String, second: String, headcount: i64) {
    world.stations.insert(first, CERES);
    world.stations.insert(second, VESTA);
    world.headcount = headcount;
}

#[given(expr = "une demande {string} ouverte à {string}")]
#[when(expr = "le monde publie une demande {string} à {string}")]
fn open(world: &mut QuestWorld, _template: String, station: String) {
    assert_eq!(
        world.station(&station),
        CERES,
        "the scenarios publish at Cérès"
    );
    world.open_request();
}

#[given(expr = "deux mondes de même racine de hasard")]
fn twins(world: &mut QuestWorld) {
    world.twins = vec![world.build(), world.build()];
}

#[given(expr = "le personnage dans le hall de {string}")]
fn in_hall(world: &mut QuestWorld, station: String) {
    let station = world.station(&station);
    world.enter_hall(PLAYER, station);
}

#[given(expr = "une demande {string} déjà acceptée par un autre personnage")]
fn taken(world: &mut QuestWorld, _template: String) {
    world.open_request();
    world.enter_hall(OTHER, CERES);
    world.accept(OTHER).expect("the other character accepts");
    world.enter_hall(PLAYER, CERES);
}

#[given(expr = "une quête acceptée par le personnage")]
fn accepted(world: &mut QuestWorld) {
    world.open_request();
    world.enter_hall(PLAYER, CERES);
    world.accept(PLAYER).expect("the character accepts");
}

#[given(expr = "le personnage dans le hall de {string} avec le destinataire présent")]
fn in_hall_with_recipient(world: &mut QuestWorld, station: String) {
    let station = world.station(&station);
    let (_, request) = world.request();
    assert_eq!(request.recipient_station, station);
    assert_eq!(world.kernel().crew_dead_at(request.recipient), None);
    world.enter_hall(PLAYER, station);
}

#[given(expr = "le destinataire mort")]
fn recipient_dead(world: &mut QuestWorld) {
    let (_, request) = world.request();
    let station = request.recipient_station;
    let kernel = world.kernel();
    let characters = kernel.characters_at(station).len() as u64;
    let mut inhabitants: Vec<EntityId> = kernel
        .quests()
        .inhabitants()
        .filter(|(_, at)| *at == station)
        .map(|(id, _)| id)
        .collect();
    inhabitants.sort_unstable();
    inhabitants.dedup();
    let position = inhabitants
        .iter()
        .position(|id| *id == request.recipient)
        .expect("the recipient stands at its station") as u64;
    world
        .submit(
            SHOOTER,
            IntentBody::StationCharacterHit {
                handle: characters + position + 1,
            },
        )
        .expect("the shot hits the recipient");
    assert!(world.kernel().crew_dead_at(request.recipient).is_some());
    world.enter_hall(PLAYER, station);
}

#[when(expr = "le tirage de la période suivante a lieu à {string}")]
fn next_draw(world: &mut QuestWorld, station: String) {
    assert_eq!(world.station(&station), CERES);
    let root = world.root();
    let tick = root.next * TICKS_PER_DAY;
    world.kernel().advance_to(tick).expect("the world advances");
    world.tick = tick;
}

#[when(expr = "le monde démarre")]
fn starts(world: &mut QuestWorld) {
    world.kernel().advance_to(1).expect("the world advances");
}

#[when(expr = "les deux avancent de {int} jours")]
fn twins_advance(world: &mut QuestWorld, days: u64) {
    for kernel in &mut world.twins {
        kernel
            .advance_to(days * TICKS_PER_DAY)
            .expect("the world advances");
    }
}

#[when(expr = "le personnage accepte la demande")]
fn accept(world: &mut QuestWorld) {
    world.refusal = world.accept(PLAYER).err();
}

#[when(expr = "le personnage remet le colis")]
fn deliver(world: &mut QuestWorld) {
    let request = world.request.expect("a request").0;
    world.refusal = world
        .submit(PLAYER, IntentBody::QuestDeliver { request })
        .err();
}

#[when(expr = "le monde avance d'un tick")]
fn one_tick(world: &mut QuestWorld) {
    let tick = world.tick + 1;
    world.kernel().advance_to(tick).expect("the world advances");
    world.tick = tick;
}

#[then(expr = "{string} a de nouveau une demande ouverte")]
fn offers_again(world: &mut QuestWorld, station: String) {
    let station = world.station(&station);
    let taken = world.request.expect("a request");
    assert!(
        world
            .kernel
            .as_ref()
            .expect("built")
            .quests()
            .requests()
            .any(|(id, r)| id != taken && r.station == station && r.stage == QuestStage::Offered)
    );
}

#[when(expr = "{int} jours passent sans acceptation")]
fn unaccepted(world: &mut QuestWorld, days: u64) {
    let tick = world.published_at + days * TICKS_PER_DAY;
    world.kernel().advance_to(tick).expect("the world advances");
    world.tick = tick;
}

#[when(expr = "{int} jours passent sans remise")]
fn undelivered(world: &mut QuestWorld, days: u64) {
    let tick = world.accepted_at + days * TICKS_PER_DAY;
    world.kernel().advance_to(tick).expect("the world advances");
    world.tick = tick;
}

#[then(expr = "un demandeur nommé est matérialisé à {string}")]
fn requester_materialized(world: &mut QuestWorld, station: String) {
    let (_, request) = world.request();
    assert_eq!(request.station, world.station(&station));
    assert_eq!(world.materialized(request.requester), Some(request.station));
    assert!(
        world
            .kernel()
            .quests()
            .inhabitant_name(request.requester)
            .is_some()
    );
}

#[then(expr = "un destinataire nommé est matérialisé à {string}")]
fn recipient_materialized(world: &mut QuestWorld, station: String) {
    let (_, request) = world.request();
    assert_eq!(request.recipient_station, world.station(&station));
    assert_eq!(
        world.materialized(request.recipient),
        Some(request.recipient_station)
    );
    assert!(
        world
            .kernel()
            .quests()
            .inhabitant_name(request.recipient)
            .is_some()
    );
}

#[then(expr = "la cohorte de {string} compte {int} habitants")]
fn cohort_headcount(world: &mut QuestWorld, station: String, headcount: i64) {
    let station = world.station(&station);
    let total: i64 = world
        .kernel()
        .population()
        .cohorts()
        .filter(|(_, cohort)| cohort.station == station)
        .map(|(_, cohort)| cohort.headcount)
        .sum();
    assert_eq!(total, headcount);
}

#[then(expr = "l'effectif total des habitants est inchangé")]
fn total_unchanged(world: &mut QuestWorld) {
    let expected = 2 * world.headcount;
    let kernel = world.kernel();
    let cohorts: i64 = kernel
        .population()
        .cohorts()
        .map(|(_, cohort)| cohort.headcount)
        .sum();
    let inhabitants = kernel.quests().inhabitants().count() as i64;
    assert_eq!(cohorts + inhabitants, expected);
}

#[then(expr = "aucune nouvelle demande n'est publiée à {string}")]
fn no_new_request(world: &mut QuestWorld, station: String) {
    let station = world.station(&station);
    assert_eq!(
        world.requests_at(station),
        vec![world.request.expect("a request")]
    );
}

#[then(expr = "chaque station a une demande ouverte")]
fn every_station_offers(world: &mut QuestWorld) {
    let quests = world.kernel.as_ref().expect("built").quests();
    for station in world.stations.values() {
        assert!(
            quests
                .requests()
                .any(|(_, r)| r.station == *station && r.stage == QuestStage::Offered),
            "an open request at {station:?}"
        );
    }
}

#[then(expr = "ils publient les mêmes demandes avec les mêmes habitants")]
fn same_requests(world: &mut QuestWorld) {
    let first = quest_facts(&world.twins[0]);
    assert!(
        first.iter().any(|(_, fact)| matches!(fact,
            FactPayload::Declared(declared) if declared.fact.name == "quest.request.published")),
        "the worlds publish requests"
    );
    assert_eq!(first, quest_facts(&world.twins[1]));
}

#[then(expr = "le personnage porte un colis dont le propriétaire est le demandeur")]
fn carries_parcel(world: &mut QuestWorld) {
    let (id, request) = world.request();
    let parcel = world
        .kernel()
        .personal_items()
        .instance(kernel::ItemId(QuestRequest::parcel(id)))
        .expect("the parcel");
    assert_eq!(parcel.item_type, ItemTypeId(PARCEL_TYPE));
    assert_eq!(parcel.owner, request.requester);
    assert_eq!(parcel.location, ItemLocation::Carried(PLAYER));
}

#[then(expr = "l'échéance de la quête est dans {int} jours")]
fn due(world: &mut QuestWorld, days: u64) {
    let (_, request) = world.request();
    let (character, due) = request.accepted.expect("an accepted request");
    assert_eq!(character, PLAYER);
    assert_eq!(due, world.accepted_at + days * TICKS_PER_DAY);
}

#[then(expr = "l'acceptation est refusée")]
fn acceptance_refused(world: &mut QuestWorld) {
    assert!(world.refusal.is_some(), "the acceptance is refused");
    let (_, request) = world.request();
    assert_ne!(
        request.accepted.map(|(character, _)| character),
        Some(PLAYER)
    );
}

#[then(expr = "le destinataire possède et porte le colis")]
fn recipient_holds_parcel(world: &mut QuestWorld) {
    assert_eq!(world.refusal, None);
    let (id, request) = world.request();
    let parcel = world
        .kernel()
        .personal_items()
        .instance(kernel::ItemId(QuestRequest::parcel(id)))
        .expect("the parcel");
    assert_eq!(parcel.owner, request.recipient);
    assert_eq!(parcel.location, ItemLocation::Carried(request.recipient));
}

#[then(expr = "le personnage possède une {string}")]
fn owns(world: &mut QuestWorld, name: String) {
    let item_type = ItemTypeId(world.item_type(&name));
    assert!(
        world
            .kernel()
            .personal_items()
            .instances()
            .any(|item| item.owner == PLAYER && item.item_type == item_type)
    );
}

#[then(expr = "la quête est terminée par la remise")]
fn delivered(world: &mut QuestWorld) {
    assert_eq!(world.request().1.stage, QuestStage::Delivered);
}

#[then(expr = "la remise est refusée")]
fn delivery_refused(world: &mut QuestWorld) {
    assert!(world.refusal.is_some(), "the delivery is refused");
    assert_eq!(world.request().1.stage, QuestStage::Accepted);
}

#[then(expr = "le personnage ne reçoit aucune récompense")]
fn no_reward(world: &mut QuestWorld) {
    let (id, _) = world.request();
    assert!(
        world
            .kernel()
            .personal_items()
            .instance(kernel::ItemId(QuestRequest::reward(id)))
            .is_none()
    );
}

#[then(expr = "la demande est expirée")]
fn expired(world: &mut QuestWorld) {
    assert_eq!(world.request().1.stage, QuestStage::Expired);
}

#[then(expr = "la quête est échouée")]
fn failed(world: &mut QuestWorld) {
    assert_eq!(world.request().1.stage, QuestStage::Failed);
}

#[then(expr = "le personnage porte toujours le colis")]
fn still_carries(world: &mut QuestWorld) {
    let (id, _) = world.request();
    let parcel = world
        .kernel()
        .personal_items()
        .instance(kernel::ItemId(QuestRequest::parcel(id)))
        .expect("the parcel");
    assert_eq!(parcel.location, ItemLocation::Carried(PLAYER));
}

#[then(expr = "le propriétaire du colis est toujours le demandeur")]
fn still_owned(world: &mut QuestWorld) {
    let (id, request) = world.request();
    let parcel = world
        .kernel()
        .personal_items()
        .instance(kernel::ItemId(QuestRequest::parcel(id)))
        .expect("the parcel");
    assert_eq!(parcel.owner, request.requester);
}

#[tokio::main]
async fn main() {
    QuestWorld::cucumber()
        .fail_on_skipped()
        .run_and_exit("tests/features/quete-du-colis-personnel.feature")
        .await;
}
