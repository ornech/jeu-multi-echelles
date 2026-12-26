//! The quests other than the plain parcel (QC-R1): an item an inhabitant asks for, a parcel
//! whose recipient sends something back, and a reward in credits.
//! The world is two stations with a cohort each, one of them publishing for the player.

mod common;
mod market_support;
mod population_support;

use std::collections::{BTreeMap, BTreeSet};

use kernel::{
    EntityId, FactPayload, Intent, IntentBody, ItemId, ItemLocation, ItemTypeId, Kernel,
    LedgerDirection, Owner, QuestRequest, QuestReward, QuestStage,
};
use market_support::{fields, inject};

const TICKS_PER_DAY: u64 = 1_440;
const HALL_MODULE: u32 = 1;
const LAYOUT: &str = r#"{"public_hall":1,"modules":[{"id":1,"rect":[0,0,10000,10000]}]}"#;
const CERES: EntityId = EntityId(10);
const VESTA: EntityId = EntityId(20);
const AUTHORITY: EntityId = EntityId(30);
const CATEGORY: i64 = 1;
const ROOM: &str = "corridor";
const PARCEL: ItemTypeId = ItemTypeId(1);
const REPLY: ItemTypeId = ItemTypeId(2);
const LAMP: ItemTypeId = ItemTypeId(3);
const PRIZE: ItemTypeId = ItemTypeId(4);
const PLAYER: EntityId = EntityId(60);
const LAMP_ITEM: ItemId = ItemId(9_000);
/// One vessel at each station, with the place aboard; the player goes from one to the other.
const VESSELS: [(EntityId, EntityId, EntityId); 2] = [
    (CERES, EntityId(41), EntityId(40)),
    (VESTA, EntityId(51), EntityId(50)),
];

struct Template {
    parcel: Option<ItemTypeId>,
    reply: Option<ItemTypeId>,
    wanted: Vec<ItemTypeId>,
    rewards: Vec<ItemTypeId>,
    sums: Vec<u64>,
    steps: &'static [&'static str],
}

const STEPS: [&str; 7] = [
    "offered",
    "accepted",
    "delivered",
    "refused",
    "expired",
    "failed",
    "answered",
];

impl Template {
    fn asked() -> Self {
        Self {
            parcel: None,
            reply: None,
            wanted: vec![LAMP],
            rewards: vec![PRIZE],
            sums: Vec::new(),
            steps: &STEPS[..6],
        }
    }

    fn answered() -> Self {
        Self {
            parcel: Some(PARCEL),
            reply: Some(REPLY),
            wanted: Vec::new(),
            steps: &STEPS,
            ..Self::asked()
        }
    }

    fn paid(self, sum: u64) -> Self {
        Self {
            rewards: Vec::new(),
            sums: vec![sum],
            ..self
        }
    }

    fn fact(&self) -> FactPayload {
        let texts = self
            .steps
            .iter()
            .map(|step| (*step, format!("quest.test.{step}")));
        FactPayload::QuestTemplateDefined {
            template: 1,
            parcel_type: self.parcel,
            reply_type: self.reply,
            wanted: self.wanted.clone(),
            hunt: false,
            smuggling: false,
            rewards: self.rewards.clone(),
            sums: self.sums.clone(),
            period_ticks: TICKS_PER_DAY,
            max_offers: 1,
            validity_ticks: 5 * TICKS_PER_DAY,
            delay_ticks: 20 * TICKS_PER_DAY,
            texts: texts
                .map(|(step, text)| (step.to_string(), text))
                .collect::<BTreeMap<_, _>>(),
        }
    }
}

struct Trial {
    kernel: Kernel,
    tick: u64,
    request: EntityId,
}

fn declared_world() -> Kernel {
    let reason = common::reason();
    let mut kernel = Kernel::new("r1");
    kernel
        .record_rules(0, market_support::credit_types(), Vec::new())
        .expect("the credit types");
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
    for motive in [population_support::INITIAL, "credit.initial"] {
        facts.push(market_support::ledger_reason(
            motive,
            LedgerDirection::Creation,
        ));
    }
    facts.push(population_support::convention());
    facts.push(FactPayload::LedgerUnitDefined {
        unit: "credit".into(),
        designation: "unit.credit".into(),
        decimals: 3,
        reason: reason.clone(),
    });
    facts.push(market_support::credit_convention(reason));
    for item_type in [PARCEL, REPLY, LAMP, PRIZE] {
        facts.push(FactPayload::PersonalItemTypeDefined {
            item_type,
            equipable: false,
        });
    }
    for fact in facts {
        kernel.record_world_fact(0, fact).expect("a definition");
    }
    kernel
}

fn objects() -> Vec<FactPayload> {
    let reason = common::reason();
    let place = |place, name: Option<&str>| FactPayload::PlaceCreationCompleted {
        place,
        enclosing_place: None,
        name: name.map(Into::into),
        docks: name.map(|_| 1),
        reason: reason.clone(),
    };
    let organization = population_support::ORGANIZATION;
    let mut facts = vec![
        place(CERES, Some("Ceres")),
        place(VESTA, Some("Vesta")),
        population_support::organization(AUTHORITY.0, organization),
        population_support::authority(CERES.0, organization),
        population_support::authority(VESTA.0, organization),
        population_support::category(CATEGORY, organization),
    ];
    for (station, cohort) in [(CERES, EntityId(11)), (VESTA, EntityId(21))] {
        facts.push(FactPayload::CohortDeclared {
            cohort,
            station,
            category: CATEGORY,
            headcount: 200,
        });
    }
    facts.push(FactPayload::CharacterCreationCompleted {
        character: EntityId(63),
        name: "Owner".into(),
        place: CERES,
        reason: reason.clone(),
    });
    let mut next = 100;
    for (station, vessel, aboard) in VESSELS {
        let identity = format!("PI-{}", vessel.0);
        facts.push(place(aboard, None));
        facts.push(FactPayload::VesselRegistrationCompleted {
            vessel,
            owner: Owner::Character(EntityId(63)),
            vessel_class: common::vessel_class().0,
            place: aboard,
            moored_at: station,
            dock: Some(1),
            permanent_identity: identity.clone(),
            name: identity,
            flag: "reference_flag".into(),
            categories: common::vessel_class().1,
            systems: common::systems(|| {
                next += 1;
                EntityId(next)
            }),
            modules: Vec::new(),
            reason: reason.clone(),
        });
    }
    facts.push(FactPayload::CharacterCreationCompleted {
        character: PLAYER,
        name: "Player".into(),
        place: VESSELS[0].2,
        reason: reason.clone(),
    });
    facts.push(FactPayload::VesselCrewMemberAssigned {
        vessel: VESSELS[0].1,
        character: PLAYER,
        role: None,
        reason,
    });
    facts.push(FactPayload::PersonalItemInstanceDeclared {
        item: LAMP_ITEM,
        item_type: LAMP,
        owner: PLAYER,
        location: ItemLocation::Carried(PLAYER),
        quantity: 1,
    });
    facts
}

/// A world with this only template, the player in the hall of the requester; the accounts of
/// the stations hold `funds` thousandths of a credit, that of the player nothing.
fn trial(template: &Template, funds: i64) -> Trial {
    let mut kernel = declared_world();
    kernel
        .record_world_fact(0, template.fact())
        .expect("a valid template");
    let layouts = [CERES, VESTA].map(|s| (s, "layout".to_string(), LAYOUT.to_string()));
    kernel
        .import_zero_state_with_layouts(objects(), kernel::Policies::default(), layouts.into())
        .expect("the zero state");
    kernel.advance_to(1).expect("the world advances");
    for station in [CERES, VESTA] {
        let values = [("station", station.0 as i64), ("initial_balance", funds)];
        inject(&mut kernel, 1, "credit.account.opened", fields(&values)).expect("an account");
    }
    let values = [("owner", PLAYER.0 as i64), ("initial_balance", 0)];
    inject(
        &mut kernel,
        1,
        "credit.owner_account.opened",
        fields(&values),
    )
    .expect("an account");
    let request = kernel
        .quests()
        .requests()
        .find(|(_, request)| request.station == CERES)
        .expect("a request at Ceres")
        .0;
    let mut trial = Trial {
        kernel,
        tick: 1,
        request,
    };
    trial.enter_hall(CERES);
    trial
}

impl Trial {
    fn submit(&mut self, body: IntentBody) -> Result<(), String> {
        self.tick += 1;
        let intent = Intent {
            intent_id: format!("quest-{}", self.tick),
            character: PLAYER,
            session_character: PLAYER,
            body,
        };
        self.kernel
            .submit_intent(self.tick, &intent)
            .map(drop)
            .map_err(|refusal| format!("{refusal:?}"))
    }

    fn enter_hall(&mut self, station: EntityId) {
        let vessel = VESSELS.iter().find(|v| v.0 == station).expect("a vessel").1;
        if self.kernel.room_of(PLAYER)
            != (kernel::RoomOf::InRoom {
                vessel,
                room: ROOM.into(),
            })
        {
            self.tick += 1;
            let boards = FactPayload::CharacterRoomChanged {
                character: PLAYER,
                vessel,
                from: ROOM.into(),
                to: ROOM.into(),
            };
            self.kernel
                .record_world_fact(self.tick, boards)
                .expect("the player changes vessel");
        }
        self.submit(IntentBody::StationPresence {
            module: HALL_MODULE,
            x_mm: 500,
            y_mm: 500,
            armed: false,
            present: true,
        })
        .expect("the player enters the hall");
    }

    fn accept(&mut self) {
        let request = self.request.0;
        self.submit(IntentBody::QuestAccept { request })
            .expect("the player accepts");
    }

    fn deliver(&mut self) -> Result<(), String> {
        let request = self.request.0;
        self.submit(IntentBody::QuestDeliver { request })
    }

    fn request(&self) -> &QuestRequest {
        self.kernel.quests().request(self.request).expect("known")
    }

    /// Owner and location of an item.
    fn item(&self, item: u64) -> Option<(EntityId, ItemLocation)> {
        let held = self.kernel.personal_items().instance(ItemId(item))?;
        Some((held.owner, held.location.clone()))
    }

    fn balance(&self, holder: EntityId) -> i64 {
        self.kernel.credit_balance(holder).expect("an account")
    }
}

#[test]
fn an_item_asked_for_is_handed_to_the_requester_for_the_reward() {
    let mut trial = trial(&Template::asked(), 0);
    let request = trial.request().clone();
    assert_eq!(request.recipient, request.requester);
    assert_eq!(request.meeting(), (request.requester, CERES));
    let seen = trial.kernel.quests().inhabitants();
    let at_ceres: BTreeSet<EntityId> = seen
        .filter(|(_, at)| *at == CERES)
        .map(|(id, _)| id)
        .collect();
    assert_eq!(at_ceres, BTreeSet::from([request.requester]));
    trial.accept();
    assert_eq!(trial.item(QuestRequest::parcel(trial.request)), None);
    let ready = trial.kernel.quest_item(PLAYER, trial.request);
    assert_eq!(ready, Some(LAMP_ITEM));

    trial.deliver().expect("the lamp is handed over");
    assert_eq!(trial.request().stage, QuestStage::Delivered);
    let requester = request.requester;
    assert_eq!(
        trial.item(LAMP_ITEM.0),
        Some((requester, ItemLocation::Carried(requester)))
    );
    assert_eq!(
        trial.item(QuestRequest::reward(trial.request)),
        Some((PLAYER, ItemLocation::Carried(PLAYER)))
    );
    let again = trial.deliver().expect_err("only once");
    assert!(again.contains("quest.not_accepted"), "{again}");
}

#[test]
fn a_request_for_an_item_waits_for_the_next_draw_to_be_replaced() {
    for (template, replaced) in [(Template::asked(), false), (Template::answered(), true)] {
        let mut trial = trial(&template, 0);
        trial.accept();
        trial.kernel.advance_to(10).expect("the world advances");
        let open = |trial: &Trial| {
            let requests = trial.kernel.quests().requests();
            requests
                .filter(|(_, r)| r.station == CERES && r.stage == QuestStage::Offered)
                .count()
        };
        assert_eq!(open(&trial) == 1, replaced);
        let next = TICKS_PER_DAY;
        trial.kernel.advance_to(next).expect("the world advances");
        assert_eq!(open(&trial), 1);
    }
}

#[test]
fn an_item_asked_for_must_be_carried() {
    let template = Template {
        wanted: vec![PRIZE],
        ..Template::asked()
    };
    let mut trial = trial(&template, 0);
    trial.accept();
    assert_eq!(trial.kernel.quest_item(PLAYER, trial.request), None);
    let refusal = trial.deliver().expect_err("nothing to give");
    assert!(refusal.contains("quest.parcel_not_carried"), "{refusal}");
    assert_eq!(trial.request().stage, QuestStage::Accepted);
}

#[test]
fn a_sum_is_paid_by_the_station_which_owes_what_it_lacks() {
    for (funds, paid) in [(500_000, 200_000), (50_000, 50_000)] {
        let mut trial = trial(&Template::asked().paid(200), funds);
        trial.accept();
        let reward = trial.kernel.quest_reward(trial.request);
        assert_eq!(reward, Some(QuestReward::Sum(200)));
        trial.deliver().expect("the lamp is handed over");
        assert_eq!(trial.balance(PLAYER), paid);
        assert_eq!(trial.balance(CERES), funds - paid);
        let owed: i64 = trial.kernel.debts(CERES).iter().map(|d| d.amount).sum();
        assert_eq!(owed, 200_000 - paid);
        assert_eq!(trial.item(QuestRequest::reward(trial.request)), None);
    }
}

#[test]
fn a_reply_goes_back_to_the_requester_before_the_reward() {
    let mut trial = trial(&Template::answered(), 0);
    trial.accept();
    let request = trial.request().clone();
    assert_eq!(request.meeting(), (request.recipient, VESTA));
    trial.enter_hall(VESTA);
    trial.deliver().expect("the parcel is handed over");

    let answered = trial.request().clone();
    assert_eq!(answered.stage, QuestStage::Answered);
    assert_eq!(answered.meeting(), (request.requester, CERES));
    assert_eq!(answered.accepted, trial.request().accepted);
    let reply = QuestRequest::reply(trial.request);
    assert_eq!(
        trial.item(reply),
        Some((request.recipient, ItemLocation::Carried(PLAYER)))
    );
    assert_eq!(trial.item(QuestRequest::reward(trial.request)), None);
    let early = trial.deliver().expect_err("the requester is at Ceres");
    assert!(early.contains("quest.not_in_hall"), "{early}");

    trial.enter_hall(CERES);
    trial.deliver().expect("the reply is handed over");
    assert_eq!(trial.request().stage, QuestStage::Delivered);
    assert_eq!(
        trial.item(reply),
        Some((request.requester, ItemLocation::Carried(request.requester)))
    );
    assert_eq!(
        trial.item(QuestRequest::reward(trial.request)),
        Some((PLAYER, ItemLocation::Carried(PLAYER)))
    );
}

#[test]
fn a_reply_that_comes_too_late_loses_the_quest() {
    let mut trial = trial(&Template::answered(), 0);
    trial.accept();
    trial.enter_hall(VESTA);
    trial.deliver().expect("the parcel is handed over");
    let (_, due) = trial.request().accepted.expect("accepted");
    trial.kernel.advance_to(due).expect("the world advances");
    trial.tick = due;
    assert_eq!(trial.request().stage, QuestStage::Failed);
    assert!(trial.deliver().is_err());
}

#[test]
fn a_template_asks_for_one_thing_and_promises_another() {
    let refused = [
        (
            Template {
                wanted: Vec::new(),
                ..Template::asked()
            },
            "NoTask",
        ),
        (
            Template {
                parcel: Some(PARCEL),
                ..Template::asked()
            },
            "NoTask",
        ),
        (
            Template {
                reply: Some(REPLY),
                ..Template::asked()
            },
            "NoTask",
        ),
        (
            Template {
                rewards: Vec::new(),
                ..Template::asked()
            },
            "NoReward",
        ),
        (Template::asked().paid(0), "NoReward"),
        (
            Template {
                steps: &STEPS[..6],
                ..Template::answered()
            },
            "MissingText",
        ),
    ];
    for (template, code) in refused {
        let refusal = declared_world()
            .record_world_fact(0, template.fact())
            .expect_err(code);
        let shown = format!("{refusal:?}");
        assert!(shown.contains(code), "{shown}");
    }
}
