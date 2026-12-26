//! Pirates' interception on the starting world (`specs/noyau/interception.md`, IN-T01 to IN-T40).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{
    AftermathView, Cargo, Damage, EntityId, FactPayload, Intent, IntentBody, InterceptionPolicy,
    Kernel, Outcome, PilotView, Policies, Rest, Tier,
};
use world::starting::StartingWorld;

#[path = "interception/customs.rs"]
mod customs;

const DEPARTURE: u64 = 10;

fn time_of(tick: u64) -> i64 {
    i64::try_from(tick).unwrap() * 60_000
}
const NOTICE: &str = "station.police.wanted.issued";
/// A container put aboard by the test: the vessel starts without any.
const CONTAINER: EntityId = EntityId(990_000_000);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn source() -> &'static StartingWorld {
    static WORLD: OnceLock<StartingWorld> = OnceLock::new();
    WORLD.get_or_init(|| {
        let mut files = starting_world::Sources::read(
            &root().join("data/monde-depart"),
            &root().join("data/catalogue"),
        )
        .expect("the starting files");
        // A second account, without a vessel, for a player who joins the crew.
        if files.game.matches("[[compte]]").count() < 2 {
            let account = files.game.split_once("[[compte]]").expect("an account").1;
            let second = account
                .lines()
                .filter(|line| !line.starts_with("vaisseau = "))
                .map(|line| format!("{}\n", line.replace("compte-test", "compte-b")))
                .collect::<String>();
            files.game.push_str(&format!("\n[[compte]]{second}"));
        }
        world::starting::load_files(&root(), &files).expect("the starting world loads")
    })
}

/// The declaration of a container in the hold of the player's vessel.
fn container_aboard() -> FactPayload {
    let source = source();
    let player = source.kernel.controlled_character(&source.accounts[0]);
    let own = source.kernel.vessel_view(player.unwrap()).unwrap().vessel;
    let hold = source
        .objects
        .iter()
        .find_map(|object| match object {
            FactPayload::VesselRegistrationCompleted {
                vessel, modules, ..
            } if *vessel == own => modules.iter().find(|module| module.module == "hold"),
            _ => None,
        })
        .expect("a hold aboard");
    Cargo::declaration(CONTAINER.0 as i64, hold.installed_module.0 as i64)
}

/// The same chance of an attack around every place, in thousandths.
fn everywhere(chance: u32) -> impl Fn(&mut InterceptionPolicy) {
    move |policy| {
        for territory in policy.territories.values_mut() {
            territory.chance = chance;
        }
        policy.prey.clear();
    }
}

/// The player's vessel, the place where it is moored and its owner.
fn moored() -> (EntityId, EntityId, EntityId) {
    let kernel = &source().kernel;
    let player = kernel.controlled_character(&source().accounts[0]).unwrap();
    let vessel = kernel.vessel_view(player).unwrap().vessel;
    let berth = kernel.moored_at(vessel).expect("moored");
    let owner = kernel.vessel_owner(vessel).expect("owned");
    (vessel, berth, owner)
}

/// The starting world with its interception policy changed by a test.
fn world_with(change: impl Fn(&mut InterceptionPolicy)) -> Kernel {
    world_under(|policies| change(policies.interception.as_mut().expect("the policy")))
}

/// The same with any of its policies changed.
fn world_under(change: impl Fn(&mut Policies)) -> Kernel {
    world_defined(change, Vec::new(), Some(container_aboard()))
}

/// The same with some more definitions, and what the test puts aboard.
fn world_defined(
    change: impl Fn(&mut Policies),
    more: Vec<FactPayload>,
    aboard: Option<FactPayload>,
) -> Kernel {
    let source = source();
    let definitions = source
        .kernel
        .fact_log()
        .facts()
        .iter()
        .map(|fact| fact.payload())
        .filter(|payload| {
            payload.is_definition()
                || matches!(
                    payload,
                    FactPayload::FactTypeDefined(_) | FactPayload::RuleDefined(_)
                )
        })
        .cloned()
        .chain(more)
        .collect();
    let layouts = source
        .layouts
        .places()
        .map(|place| {
            let layout = source.layouts.layout(place).unwrap().unwrap();
            (place, places::GENERATOR_VERSION.to_owned(), layout)
        })
        .collect();
    let mut policies = source.sources.policies();
    change(&mut policies);
    let mut objects = source.objects.clone();
    objects.extend(aboard);
    let mut kernel = Kernel::from_genesis("r1", definitions).unwrap();
    kernel
        .import_zero_state_with_layouts(objects, policies, layouts)
        .unwrap();
    kernel
}

struct Voyage {
    kernel: Kernel,
    player: EntityId,
    vessel: EntityId,
    intents: u32,
}

impl Voyage {
    /// The player's vessel at its berth, the player on the bridge.
    fn at_berth(chance: u32, loaded: bool) -> Self {
        Self::under(everywhere(chance), loaded)
    }

    /// The same in a world with another interception policy.
    fn under(change: impl Fn(&mut InterceptionPolicy), loaded: bool) -> Self {
        Self::aboard(world_with(change), loaded)
    }

    /// The same in a world already made.
    fn aboard(kernel: Kernel, loaded: bool) -> Self {
        let player = kernel
            .controlled_character(&source().accounts[0])
            .expect("the account controls a character");
        let view = kernel.vessel_view(player).unwrap();
        let mut voyage = Self {
            vessel: view.vessel,
            kernel,
            player,
            intents: 0,
        };
        voyage.reach_bridge(0);
        // What the server declares when the session of the player opens.
        let rest = kernel::Rest::Awake;
        voyage
            .submit(1, IntentBody::Rest { rest })
            .expect("present");
        if loaded {
            voyage.load();
        }
        voyage.kernel.advance_to(DEPARTURE).unwrap();
        voyage
    }

    /// Another player joins the crew.
    fn joined(&mut self, tick: u64) -> EntityId {
        let guest = self
            .kernel
            .controlled_character(&source().accounts[1])
            .expect("the second account controls a character");
        let assigned = FactPayload::VesselCrewMemberAssigned {
            vessel: self.vessel,
            character: guest,
            role: None,
            reason: "crew_service".into(),
        };
        self.kernel.record_world_fact(tick, assigned).unwrap();
        // The game records this fact from the answer to an invitation, without a definition.
        let joined = kernel::FactTypeDefinition {
            name: "crew.guest.joined".to_owned(),
            version: 1,
            emitters: vec![kernel::Emitter::IntentValidator],
            fields: ["guest", "vessel", "former"]
                .map(|field| (field.to_owned(), kernel::FieldKind::Integer))
                .into(),
            optional: Default::default(),
            variables: BTreeMap::new(),
        };
        self.kernel
            .record_rules(tick, vec![joined], Vec::new())
            .unwrap();
        let fact = kernel::TypeRef {
            name: "crew.guest.joined".into(),
            version: 1,
        };
        let fields = [
            ("guest", i64::try_from(guest.0).unwrap()),
            ("vessel", i64::try_from(self.vessel.0).unwrap()),
            ("former", 0),
        ]
        .map(|(name, value)| (name.to_owned(), value));
        self.kernel
            .inject_source_fact(tick, kernel::Emitter::IntentValidator, fact, fields.into())
            .unwrap();
        guest
    }

    fn reach_bridge(&mut self, tick: u64) {
        let at = i64::try_from(tick).unwrap() * 60_000;
        let pieces = self.kernel.vessel_view(self.player).unwrap().plan.pieces;
        let found = pieces.into_iter().any(|piece| {
            let _ = self.submit(tick, IntentBody::RoomMove { room: piece.piece });
            self.kernel.pilot_view(self.player, at) != PilotView::Unavailable
        });
        assert!(found, "a bridge");
    }

    fn submit(&mut self, tick: u64, body: IntentBody) -> Result<(), String> {
        self.intents += 1;
        let intent = Intent {
            intent_id: format!("interception-{}", self.intents),
            character: self.player,
            session_character: self.player,
            body,
        };
        self.kernel
            .submit_intent(tick, &intent)
            .map(|_| ())
            .map_err(|rejection| rejection.reason().to_owned())
    }

    fn cargo(&self) -> i64 {
        let container = self.kernel.cargo_container(CONTAINER).unwrap();
        container.lines.iter().map(|line| line.quantity).sum()
    }

    fn load(&mut self) {
        let station = self.kernel.moored_at(self.vessel).unwrap();
        let good = source()
            .objects
            .iter()
            .find_map(|object| match object {
                FactPayload::Declared(fact) if fact.fact.name == "market.line.declared" => {
                    (fact.fields["station"] == station.0 as i64 && fact.fields["initial_stock"] > 1)
                        .then(|| fact.fields["good"])
                }
                _ => None,
            })
            .expect("a good in stock");
        let fields = BTreeMap::from([
            ("container".to_owned(), CONTAINER.0 as i64),
            ("station".to_owned(), station.0 as i64),
            ("good".to_owned(), good),
            ("quantity".to_owned(), 1),
        ]);
        let fact = kernel::TypeRef {
            name: "cargo.container.loaded".to_owned(),
            version: 1,
        };
        self.kernel
            .inject_source_fact(1, kernel::Emitter::WorldEngine, fact, fields)
            .expect("loaded");
        assert!(self.cargo() > 0);
    }

    /// A place with a dock other than the one the vessel left.
    fn elsewhere(&self) -> String {
        let (_, berth, _) = moored();
        let mut docks = self.kernel.docks().into_iter();
        docks.find(|(place, _, _)| *place != berth).unwrap().1
    }

    fn order_clearance(&mut self, tick: u64) -> Result<(), String> {
        let destination = self.elsewhere();
        self.submit(
            tick,
            IntentBody::ClearanceOrder {
                destination,
                acceleration_mm_s2: 9_810,
                distance_m: 100_000,
            },
        )
    }

    /// Leaves the berth and goes on until the attack; its tick is returned.
    fn attacked() -> (Self, u64) {
        let mut voyage = Self::at_berth(1000, true);
        voyage.order_clearance(DEPARTURE).expect("cleared");
        let since = voyage
            .attack_within(DEPARTURE, 30)
            .expect("an attack during the clearance");
        (voyage, since)
    }

    /// Goes on for some ticks until an attack; its tick is returned.
    fn attack_within(&mut self, from: u64, ticks: u64) -> Option<u64> {
        (from..from + ticks).find(|tick| {
            self.kernel.advance_to(*tick).unwrap();
            self.under_attack(*tick)
        })
    }

    /// The same under other policies.
    fn attacked_under(change: impl Fn(&mut Policies)) -> (Self, u64) {
        let kernel = world_under(|policies| {
            everywhere(1000)(policies.interception.as_mut().unwrap());
            change(policies);
        });
        let mut voyage = Self::aboard(kernel, true);
        voyage.order_clearance(DEPARTURE).expect("cleared");
        let since = voyage.attack_within(DEPARTURE, 30).expect("an attack");
        (voyage, since)
    }

    fn aftermath(&self, tick: u64) -> Option<AftermathView> {
        self.kernel.interception_of(self.player, tick)?.aftermath
    }

    fn balance(&self, holder: EntityId) -> i64 {
        self.kernel.credit_balance(holder).unwrap_or(0)
    }

    /// The State that controls the place the vessel left.
    fn payer(&self) -> EntityId {
        let policy = source().sources.interception.as_ref().unwrap();
        policy.territories[&moored().1].state.expect("a State")
    }

    fn resolve(&mut self, tick: u64, outcome: Outcome, damage: Damage) -> Result<(), String> {
        self.submit(tick, IntentBody::InterceptionResolve { outcome, damage })
    }

    fn under_attack(&self, tick: u64) -> bool {
        self.kernel
            .interception_of(self.player, tick)
            .is_some_and(|view| view.encounter.is_some())
    }
}

/// IN-T01: a loaded vessel meets a pirate, known by its class and registration, always the same
/// for the same root of chance.
#[test]
fn a_loaded_vessel_meets_a_pirate_during_its_clearance() {
    let (first, since) = Voyage::attacked();
    let view = first.kernel.interception_of(first.player, since).unwrap();
    let encounter = view.encounter.unwrap();
    let (class, registration) = view.attacker.unwrap();
    assert!(!class.is_empty() && !registration.is_empty());
    assert_ne!(encounter.attacker, first.vessel);
    assert_eq!(encounter.since, since);
    assert!(encounter.until > since);
    let (second, _) = Voyage::attacked();
    assert_eq!(
        second.kernel.interception_of(second.player, since),
        first.kernel.interception_of(first.player, since)
    );
}

/// IN-T02: a chance of zero or an absent player attracts nobody.
#[test]
fn a_safe_place_or_an_absent_player_attracts_nobody() {
    for (chance, away) in [(0, false), (1000, true)] {
        let mut voyage = Voyage::at_berth(chance, true);
        voyage.order_clearance(DEPARTURE).unwrap();
        if away {
            voyage
                .submit(DEPARTURE, IntentBody::Rest { rest: Rest::Away })
                .unwrap();
        }
        for tick in DEPARTURE..DEPARTURE + 30 {
            voyage.kernel.advance_to(tick).unwrap();
            assert!(!voyage.under_attack(tick), "{chance} {away}");
        }
    }
}

/// IN-T03: a crew that repels or escapes its attacker keeps its cargo, and meets it only once.
#[test]
fn a_repelled_or_escaped_attacker_takes_nothing() {
    for outcome in [Outcome::Repelled, Outcome::Escaped] {
        let (mut voyage, since) = Voyage::attacked();
        let cargo = voyage.cargo();
        voyage
            .resolve(since + 1, outcome, Damage::default())
            .unwrap();
        assert!(!voyage.under_attack(since + 1));
        assert_eq!(
            voyage.resolve(since + 1, outcome, Damage::default()),
            Err("interception.none".to_owned())
        );
        voyage.kernel.advance_to(since + 60).unwrap();
        assert_eq!(voyage.cargo(), cargo);
        assert!(!voyage.under_attack(since + 60));
    }
}

/// IN-T04: a crew that yields, or that nobody defends, loses its cargo and flies on.
#[test]
fn a_surrender_or_no_answer_costs_the_cargo() {
    let (mut yielding, since) = Voyage::attacked();
    yielding
        .resolve(since + 1, Outcome::Surrendered, Damage::default())
        .unwrap();
    assert_eq!(yielding.cargo(), 0);
    let view = yielding
        .kernel
        .interception_of(yielding.player, since + 1)
        .unwrap();
    assert!(view.encounter.is_none() && view.damage.is_none());
    let aftermath = view.aftermath.unwrap();
    assert_eq!(aftermath.ended, since + 1);
    assert_eq!(aftermath.outcome, Outcome::Surrendered);
    assert_eq!(aftermath.lost.iter().map(|(_, lost)| lost).sum::<i64>(), 1);
    assert_eq!(aftermath.bounty, None);

    let (mut silent, since) = Voyage::attacked();
    let until = silent
        .kernel
        .interception_of(silent.player, since)
        .unwrap()
        .encounter
        .unwrap()
        .until;
    silent.kernel.advance_to(until).unwrap();
    assert!(silent.cargo() > 0);
    silent.kernel.advance_to(until + 10).unwrap();
    assert_eq!(silent.cargo(), 0);
    assert!(!silent.under_attack(until + 10));
}

/// IN-T05: a defeat costs the cargo and the engines, which the crew repairs.
#[test]
fn a_defeated_vessel_drifts_until_its_engines_are_repaired() {
    let (mut voyage, since) = Voyage::attacked();
    let tick = since + 1;
    let radar = Damage {
        radar: true,
        ..Damage::default()
    };
    voyage.resolve(tick, Outcome::Defeated, radar).unwrap();
    assert_eq!(voyage.cargo(), 0);
    let view = voyage.kernel.interception_of(voyage.player, tick).unwrap();
    let (damage, repaired) = view.damage.unwrap();
    assert!(damage.propulsion && damage.radar && !damage.turret);
    assert_eq!(
        voyage.order_clearance(tick),
        Err("departure.propulsion_damaged".to_owned())
    );
    voyage.kernel.advance_to(repaired).unwrap();
    let view = voyage.kernel.interception_of(voyage.player, repaired);
    assert!(view.is_none_or(|view| view.damage.is_none() && view.aftermath.is_none()));
    // Adrift since, it goes on from where it is.
    assert_eq!(voyage.order_clearance(repaired), Ok(()));
}

/// IN-T06: no answer without an attack.
#[test]
fn an_outcome_without_an_attack_is_refused() {
    let mut voyage = Voyage::at_berth(0, false);
    assert_eq!(
        voyage.resolve(0, Outcome::Repelled, Damage::default()),
        Err("interception.none".to_owned())
    );
}

/// IN-T07: a world restored from its snapshot under attack goes on the same way.
#[test]
fn an_attack_survives_a_restart() {
    let (mut voyage, since) = Voyage::attacked();
    let snapshot = voyage.kernel.snapshot(since).unwrap();
    let log = voyage.kernel.fact_log().clone();
    let mut restored = Kernel::restore(&snapshot, log.clone(), log.head()).unwrap();
    assert_eq!(
        restored.interception_of(voyage.player, since),
        voyage.kernel.interception_of(voyage.player, since)
    );
    restored.advance_to(since + 60).unwrap();
    voyage.kernel.advance_to(since + 60).unwrap();
    assert!(restored.fact_log().facts().len() > log.facts().len());
    assert_eq!(restored.fact_log().head(), voyage.kernel.fact_log().head());
}

/// IN-T08: the band seated at the place hunts there before any other.
#[test]
fn the_band_seated_at_the_place_attacks_first() {
    let (_, berth, _) = moored();
    let policy = source().sources.interception.as_ref().unwrap();
    let bands: std::collections::BTreeSet<EntityId> =
        policy.attackers.iter().map(|known| known.band).collect();
    assert!(bands.len() > 1, "a choice between bands");
    for band in bands.into_iter().take(3) {
        let seated = |policy: &mut InterceptionPolicy| {
            everywhere(1000)(policy);
            policy.territories.get_mut(&berth).unwrap().bands = vec![band];
        };
        let mut voyage = Voyage::under(seated, true);
        voyage.order_clearance(DEPARTURE).unwrap();
        let tick = voyage.attack_within(DEPARTURE, 30).expect("an attack");
        let view = voyage.kernel.interception_of(voyage.player, tick).unwrap();
        let attacker = view.encounter.unwrap().attacker;
        assert_eq!(voyage.kernel.vessel_owner(attacker), Some(band));
    }
}

/// IN-T09: a band spares its own vessels, at its seat from everyone and elsewhere from itself.
#[test]
fn a_band_spares_its_own_vessels() {
    let (_, berth, owner) = moored();
    let at_home = |policy: &mut InterceptionPolicy| {
        everywhere(1000)(policy);
        policy.territories.get_mut(&berth).unwrap().bands = vec![owner];
    };
    let mut voyage = Voyage::under(at_home, true);
    voyage.order_clearance(DEPARTURE).unwrap();
    assert_eq!(voyage.attack_within(DEPARTURE, 30), None);
    let among_kin = |policy: &mut InterceptionPolicy| {
        everywhere(1000)(policy);
        for attacker in &mut policy.attackers {
            attacker.band = owner;
        }
    };
    let mut voyage = Voyage::under(among_kin, true);
    voyage.order_clearance(DEPARTURE).unwrap();
    assert_eq!(voyage.attack_within(DEPARTURE, 30), None);
}

/// IN-T10: an arrival depends on the place it reaches, not on the one it left.
#[test]
fn an_arrival_depends_on_the_place_reached() {
    let (_, berth, _) = moored();
    let only_away = |policy: &mut InterceptionPolicy| {
        everywhere(1000)(policy);
        policy.territories.get_mut(&berth).unwrap().chance = 0;
    };
    let mut voyage = Voyage::under(only_away, true);
    voyage.order_clearance(DEPARTURE).unwrap();
    let destination = voyage.elsewhere();
    let mut jumped = None;
    for tick in DEPARTURE..DEPARTURE + 400 {
        voyage.kernel.advance_to(tick).unwrap();
        assert!(!voyage.under_attack(tick), "attacked around the departure");
        let order = IntentBody::JumpOrder {
            destination: destination.clone(),
            overdrive_pct: 100,
            orbit: None,
        };
        if voyage.submit(tick, order).is_ok() {
            jumped = Some(tick);
            break;
        }
    }
    let jumped = jumped.expect("a jump once cleared");
    assert!(voyage.attack_within(jumped, 3_000).is_some());
}

/// IN-T11: every place with an establishment has its danger, and the outposts of the belt and the
/// relays are riskier than the capitals.
#[test]
fn outposts_are_more_dangerous_than_capitals() {
    let policy = source().sources.interception.as_ref().unwrap();
    let files = starting_world::Sources::read(
        &root().join("data/monde-depart"),
        &root().join("data/catalogue"),
    )
    .expect("the files of the starting world");
    let bases = starting_world::settlements::settlements(&files).unwrap();
    let places = &source().sources.world["lieu"].rows;
    let chances = |chosen: &dyn Fn(&starting_world::settlements::Settlement) -> bool| -> Vec<u32> {
        places
            .iter()
            .filter_map(|place| {
                let id = place["etablissement"].as_str()?;
                let base = bases.iter().find(|base| base.id == id)?;
                let place = EntityId(place["id"].as_u64()?);
                chosen(base).then(|| policy.territories[&place].chance)
            })
            .collect()
    };
    let belt =
        |base: &starting_world::settlements::Settlement| base.zone.as_deref() == Some("ceinture");
    let capitals = chances(&|base| base.kind == "capitale" && !belt(base));
    let states = chances(&|base| belt(base) && base.kind != "habitat" && base.under_state);
    let free = chances(&|base| belt(base) && !base.under_state);
    let relays = chances(&|base| base.kind == "relais" && !belt(base));
    let highest = |chances: &[u32]| *chances.iter().max().expect("some place");
    let lowest = |chances: &[u32]| *chances.iter().min().expect("some place");
    assert!(lowest(&relays) > highest(&capitals));
    assert!(lowest(&states) > highest(&capitals));
    assert!(lowest(&free) > highest(&states));
}

/// IN-T12
#[test]
fn a_small_class_is_attacked_less_often() {
    let (vessel, _, _) = moored();
    let source = source();
    let class = source.sources.world["vaisseau"]
        .rows
        .iter()
        .find(|row| row["id"] == vessel.0)
        .and_then(|row| row["etre_de_classe"].as_str())
        .unwrap()
        .to_string();
    let attacked = |share: Option<u32>| {
        let change = |policy: &mut InterceptionPolicy| {
            assert!(policy.prey[&class] < 100, "the class of the start");
            everywhere(1000)(policy);
            policy
                .prey
                .extend(share.map(|share| (class.clone(), share)));
        };
        let mut voyage = Voyage::under(change, true);
        voyage.order_clearance(DEPARTURE).unwrap();
        voyage.attack_within(DEPARTURE, 30).is_some()
    };
    assert!(attacked(None));
    assert!(attacked(Some(100)));
    assert!(!attacked(Some(0)));
}

const ALL: Damage = Damage {
    propulsion: true,
    turret: true,
    radar: true,
};

/// IN-T13: the State that controls the place pays the bounty of an attacker driven off, out of its
/// own treasury.
#[test]
fn the_state_of_the_place_pays_the_bounty() {
    let due = source().sources.interception.as_ref().unwrap().bounty;
    assert!(due > 0);
    let (mut voyage, since) = Voyage::attacked();
    let (player, state) = (voyage.player, voyage.payer());
    let before = (voyage.balance(player), voyage.balance(state));
    voyage
        .resolve(since + 1, Outcome::Repelled, Damage::default())
        .unwrap();
    assert_eq!(voyage.balance(player), before.0 + due);
    assert_eq!(voyage.balance(state), before.1 - due);
    let (name, owed, paid) = voyage.aftermath(since + 1).unwrap().bounty.unwrap();
    assert!(!name.is_empty());
    assert_eq!((owed, paid), (due, due));

    // Fleeing earns nothing.
    let (mut voyage, since) = Voyage::attacked();
    voyage
        .resolve(since + 1, Outcome::Escaped, Damage::default())
        .unwrap();
    assert_eq!(voyage.balance(player), before.0);
    assert_eq!(voyage.aftermath(since + 1).unwrap().bounty, None);
}

/// The players aboard share a bounty and the sum of a hunt equally
/// (docs/decisions/2026-12-26-partage-des-gains-du-combat.md).
#[test]
fn the_players_aboard_share_what_a_fight_earns() {
    let (mut voyage, request, hunt) = Voyage::hunting();
    let Some(kernel::QuestReward::Sum(sum)) = voyage.kernel.quest_reward(request) else {
        panic!("a sum");
    };
    let guest = voyage.joined(DEPARTURE);
    let jumped = voyage.jump(|place| place == hunt.place);
    let since = voyage.attack_within(jumped, 5_000).expect("the band");
    let state = voyage.payer();
    let all = [voyage.player, guest, state];
    let before = all.map(|holder| voyage.balance(holder));
    voyage
        .resolve(since + 1, Outcome::Repelled, Damage::default())
        .unwrap();
    let after = all.map(|holder| voyage.balance(holder));
    let (_, _, bounty) = voyage.aftermath(since + 1).unwrap().bounty.unwrap();
    let earned = bounty + i64::try_from(sum).unwrap() * 1000;
    assert_eq!(after[0] - before[0], earned / 2);
    assert_eq!(after[1] - before[1], earned / 2);
    assert_eq!(before[2] - after[2], earned);
}

/// IN-T14: a treasury pays what it holds and no more; without a State there is no bounty.
#[test]
fn a_treasury_pays_no_more_than_it_holds() {
    let (mut voyage, since) = Voyage::attacked_under(|policies| {
        policies.interception.as_mut().unwrap().bounty = i64::MAX;
    });
    let (player, state) = (voyage.player, voyage.payer());
    let before = (voyage.balance(player), voyage.balance(state));
    voyage
        .resolve(since + 1, Outcome::Repelled, Damage::default())
        .unwrap();
    assert_eq!(voyage.balance(state), 0);
    assert_eq!(voyage.balance(player), before.0 + before.1);
    let (_, due, paid) = voyage.aftermath(since + 1).unwrap().bounty.unwrap();
    assert_eq!((due, paid), (i64::MAX, before.1));

    let (mut voyage, since) = Voyage::attacked_under(|policies| {
        let policy = policies.interception.as_mut().unwrap();
        for territory in policy.territories.values_mut() {
            territory.state = None;
        }
    });
    voyage
        .resolve(since + 1, Outcome::Repelled, Damage::default())
        .unwrap();
    assert_eq!(voyage.balance(player), before.0);
    assert_eq!(voyage.aftermath(since + 1).unwrap().bounty, None);
}

/// IN-T15: a broken system hurts the people aboard, the same ones for the same root of chance, and
/// never kills them; an intact vessel hurts nobody.
#[test]
fn a_broken_system_hurts_the_people_aboard() {
    let hurt = |wounded: u32, damage: Damage| {
        let (mut voyage, since) = Voyage::attacked_under(|policies| {
            policies.interception.as_mut().unwrap().wounded = wounded;
        });
        let before = voyage.kernel.crew_hp(voyage.player).unwrap();
        voyage.resolve(since + 1, Outcome::Escaped, damage).unwrap();
        let after = voyage.kernel.crew_hp(voyage.player).unwrap();
        (before, after, voyage.aftermath(since + 1).unwrap())
    };
    let (before, after, aftermath) = hurt(1000, ALL);
    assert!(after >= 1 && after < before);
    assert!(aftermath.self_wounded);
    let (before, after, aftermath) = hurt(1000, Damage::default());
    assert_eq!(before, after);
    assert!(!aftermath.self_wounded && aftermath.wounded.is_empty());
    assert_eq!(hurt(400, ALL), hurt(400, ALL));
}

/// IN-T16: what the attack left is told for as long as its repair lasts, across a restart.
#[test]
fn the_aftermath_is_told_for_a_while() {
    let (mut voyage, since) = Voyage::attacked();
    let tick = since + 1;
    voyage.resolve(tick, Outcome::Defeated, ALL).unwrap();
    let view = voyage.kernel.interception_of(voyage.player, tick).unwrap();
    let snapshot = voyage.kernel.snapshot(tick).unwrap();
    let log = voyage.kernel.fact_log().clone();
    let restored = Kernel::restore(&snapshot, log.clone(), log.head()).unwrap();
    assert_eq!(
        restored.interception_of(voyage.player, tick),
        Some(view.clone())
    );
    let (_, repaired) = view.damage.unwrap();
    voyage.kernel.advance_to(repaired).unwrap();
    assert_eq!(voyage.aftermath(repaired), None);
}

/// IN-T17: an attacker driven off opens the contracts kept for better known carriers.
#[test]
fn a_repelled_attacker_opens_reserved_contracts() {
    let reserved = |outcome: Option<Outcome>| {
        let (mut voyage, since) = Voyage::attacked_under(|policies| {
            policies.reputation.as_mut().unwrap().tiers = vec![Tier {
                payment: 0,
                points: 1,
            }];
        });
        if let Some(outcome) = outcome {
            voyage
                .resolve(since + 1, outcome, Damage::default())
                .unwrap();
        }
        let docks = voyage.kernel.docks();
        let mut offers = docks
            .iter()
            .flat_map(|(place, _, _)| voyage.kernel.local_delivery_contracts(*place))
            .filter(|offer| offer.status == kernel::ContractStatus::Available)
            .peekable();
        assert!(offers.peek().is_some());
        offers.any(|offer| {
            voyage
                .kernel
                .is_contract_reserved(voyage.player, offer.contract)
        })
    };
    assert!(reserved(None));
    assert!(reserved(Some(Outcome::Escaped)));
    assert!(!reserved(Some(Outcome::Repelled)));
}

/// With the rules of the starting world, nothing published at the start is kept from a newcomer,
/// and no rule touches the modest contracts.
#[test]
fn a_newcomer_finds_the_first_contracts_open() {
    let policy = source().sources.policies().reputation.unwrap();
    assert!(policy.tiers.iter().all(|tier| tier.payment > 0));
    let kernel = &source().kernel;
    let player = kernel.controlled_character(&source().accounts[0]).unwrap();
    let docks = kernel.docks();
    let mut offers = docks
        .iter()
        .flat_map(|(place, _, _)| kernel.local_delivery_contracts(*place))
        .filter(|offer| offer.status == kernel::ContractStatus::Available)
        .peekable();
    assert!(offers.peek().is_some());
    assert!(offers.all(|offer| !kernel.is_contract_reserved(player, offer.contract)));
}

/// The starting world where the player's class of vessel has some more properties.
fn world_fitted(properties: &[(&str, i64)]) -> Kernel {
    let kernel = &source().kernel;
    let player = kernel.controlled_character(&source().accounts[0]).unwrap();
    let vessel_class = kernel.vessel_view(player).unwrap().vessel_class;
    // The reason the definitions of the starting world give.
    let log = kernel.fact_log().facts();
    let reason = log
        .iter()
        .find_map(|fact| match fact.payload() {
            FactPayload::VesselClassPropertyDeclared { reason, .. } => Some(reason),
            _ => None,
        })
        .unwrap();
    let fitted = properties
        .iter()
        .map(
            |(property, value)| FactPayload::VesselClassPropertyDeclared {
                vessel_class: vessel_class.clone(),
                property: (*property).to_owned(),
                value: *value,
                reason: reason.to_owned(),
            },
        )
        .collect();
    world_defined(
        |policies| everywhere(1000)(policies.interception.as_mut().unwrap()),
        fitted,
        Some(container_aboard()),
    )
}

/// IN-T18: the parts of the vessel change its encounters: none for one that sees them all
/// coming, a shorter one for an evasive vessel, and armor protects the people aboard.
#[test]
fn the_parts_of_a_vessel_change_its_encounters() {
    let meeting = |properties: &[(&str, i64)]| {
        let mut voyage = Voyage::aboard(world_fitted(properties), true);
        voyage.order_clearance(DEPARTURE).unwrap();
        let since = voyage.attack_within(DEPARTURE, 30)?;
        let view = voyage.kernel.interception_of(voyage.player, since)?;
        Some((voyage, since, view))
    };
    let lasts = |view: &kernel::InterceptionView| {
        let encounter = view.encounter.as_ref().unwrap();
        encounter.until - view.contact.unwrap()
    };
    assert!(meeting(&[("detection", 100)]).is_none());

    let (_, _, bare) = meeting(&[]).expect("attacked");
    assert_eq!(bare.fittings, kernel::Fittings::default());
    let (mut voyage, since, fitted) =
        meeting(&[("evasion", 50), ("armor", 100), ("cannon_power", 30)]).expect("attacked");
    assert_eq!(lasts(&fitted), lasts(&bare) / 2);
    assert_eq!((fitted.fittings.armor, fitted.fittings.cannon), (100, 30));
    let (_, _, faster) = meeting(&[("cannon_rate", 200)]).expect("attacked");
    assert_eq!(faster.fittings.cannon_rate, 200);
    let before = voyage.kernel.crew_hp(voyage.player);
    voyage.resolve(since + 1, Outcome::Escaped, ALL).unwrap();
    assert_eq!(voyage.kernel.crew_hp(voyage.player), before);
    let aftermath = voyage.aftermath(since + 1).unwrap();
    assert!(!aftermath.self_wounded && aftermath.wounded.is_empty());
}

/// A world whose pirates are quiet and whose navies find every vessel they can name, and none of
/// the mute ones.
fn patrolled(policy: &mut InterceptionPolicy) {
    everywhere(0)(policy);
    let navy = policy.navy.as_mut().expect("navies");
    navy.seen = 1000;
    navy.silent = 0;
}

impl Voyage {
    /// A patrolled world where the test itself has characters wanted.
    fn patrolled(loaded: bool) -> Self {
        let notice = kernel::FactTypeDefinition {
            name: NOTICE.to_owned(),
            version: 1,
            emitters: vec![kernel::Emitter::WorldEngine],
            fields: ["authority", "target", "amount"]
                .map(|field| (field.to_owned(), kernel::FieldKind::Integer))
                .into(),
            optional: Default::default(),
            variables: BTreeMap::new(),
        };
        let kernel = world_defined(
            |policies| patrolled(policies.interception.as_mut().unwrap()),
            vec![FactPayload::FactTypeDefined(Box::new(notice))],
            Some(container_aboard()),
        );
        Self::aboard(kernel, loaded)
    }

    /// The player, wanted by the State of the place the vessel is moored at.
    fn wanted(bail: i64) -> Self {
        let mut voyage = Self::patrolled(false);
        voyage.want(DEPARTURE, voyage.payer(), bail);
        voyage
    }

    fn want(&mut self, tick: u64, state: EntityId, bail: i64) {
        let fact = kernel::TypeRef {
            name: NOTICE.to_owned(),
            version: 1,
        };
        let fields = BTreeMap::from([
            ("authority".to_owned(), state.0 as i64),
            ("target".to_owned(), self.player.0 as i64),
            ("amount".to_owned(), bail),
        ]);
        self.kernel
            .inject_source_fact(tick, kernel::Emitter::WorldEngine, fact, fields)
            .expect("wanted");
    }

    fn transponder(&mut self, tick: u64, on: bool) {
        self.submit(tick, IntentBody::TransponderSet { on })
            .expect("switched");
    }

    /// Jumps to the first place with a dock that `chosen` accepts, once cleared; the tick of
    /// the jump is returned.
    fn jump(&mut self, chosen: impl Fn(EntityId) -> bool) -> u64 {
        self.jump_from(DEPARTURE, chosen)
    }

    /// The same for a vessel that leaves its berth at `tick`.
    fn jump_from(&mut self, tick: u64, chosen: impl Fn(EntityId) -> bool) -> u64 {
        let (_, berth, _) = moored();
        let mut docks = self.kernel.docks().into_iter();
        let destination = docks
            .find(|(place, _, _)| *place != berth && chosen(*place))
            .unwrap()
            .1;
        self.order_clearance(tick).unwrap();
        (tick..tick + 400)
            .find(|tick| {
                self.kernel.advance_to(*tick).unwrap();
                let order = IntentBody::JumpOrder {
                    destination: destination.clone(),
                    overdrive_pct: 100,
                    orbit: None,
                };
                self.submit(*tick, order).is_ok()
            })
            .expect("a jump once cleared")
    }

    fn kept_out(&self, tick: u64) -> bool {
        self.kernel
            .interception_of(self.player, tick)
            .is_some_and(|view| view.kept_out)
    }
}

/// IN-T19: the navy hails the vessel of a wanted character, whatever its hold; who gives up pays
/// the bail as far as the credit goes, owes the rest to the State and keeps the cargo.
#[test]
fn the_navy_collects_the_bail_of_a_wanted_character() {
    for answered in [true, false] {
        let mut voyage = Voyage::patrolled(true);
        let (state, cargo) = (voyage.payer(), voyage.cargo());
        let (held, treasury) = (voyage.balance(voyage.player), voyage.balance(state));
        assert!(held > 0);
        voyage.want(DEPARTURE, state, held + 5_000);
        voyage.order_clearance(DEPARTURE).unwrap();
        let since = voyage.attack_within(DEPARTURE, 30).expect("stopped");
        let view = voyage.kernel.interception_of(voyage.player, since).unwrap();
        let (name, fires) = view.navy.expect("a navy");
        let until = view.encounter.unwrap().until;
        assert!(!name.is_empty() && view.contact < Some(fires) && fires < until);
        let ended = if answered {
            voyage
                .resolve(since + 1, Outcome::Surrendered, Damage::default())
                .unwrap();
            since + 1
        } else {
            (since..since + 60)
                .find(|tick| {
                    voyage.kernel.advance_to(*tick).unwrap();
                    !voyage.under_attack(*tick)
                })
                .expect("an end")
        };
        let told = voyage.aftermath(ended).unwrap();
        let (due, paid) = told.bail.expect("a bail");
        assert_eq!(told.navy, Some(name));
        assert_eq!(due, held + 5_000);
        assert!(paid > 0 && paid <= held);
        assert_eq!(voyage.balance(voyage.player), held - paid);
        assert!(voyage.balance(state) >= treasury.min(0) + paid);
        assert_eq!(voyage.kernel.fines_owed(voyage.player), due - paid);
        assert!(voyage.kernel.wanted_notices(voyage.player).is_empty());
        assert_eq!(voyage.cargo(), cargo);
    }
}

/// IN-T20: the navy leaves the others alone; driving it off brings no bounty and the notice stays.
#[test]
fn the_navy_only_wants_the_wanted() {
    let mut quiet = Voyage::patrolled(true);
    quiet.order_clearance(DEPARTURE).unwrap();
    assert!(quiet.attack_within(DEPARTURE, 30).is_none());

    let mut voyage = Voyage::wanted(5_000);
    voyage.order_clearance(DEPARTURE).unwrap();
    let since = voyage.attack_within(DEPARTURE, 30).expect("stopped");
    voyage
        .resolve(since + 1, Outcome::Repelled, Damage::default())
        .unwrap();
    let told = voyage.aftermath(since + 1).unwrap();
    assert_eq!((told.bounty, told.bail), (None, None));
    assert_eq!(voyage.kernel.wanted_notices(voyage.player).len(), 1);
}

/// IN-T21: a mute vessel is only an echo; its transponder switched on again near the place names
/// it to the navy.
#[test]
fn a_mute_vessel_escapes_the_navy_until_it_names_itself() {
    let mut voyage = Voyage::wanted(5_000);
    voyage.transponder(DEPARTURE, false);
    voyage.order_clearance(DEPARTURE).unwrap();
    assert!(voyage.attack_within(DEPARTURE, 8).is_none());
    let view = voyage
        .kernel
        .interception_of(voyage.player, DEPARTURE + 8)
        .unwrap();
    assert!(view.mute);
    voyage.transponder(DEPARTURE + 8, true);
    assert!(voyage.attack_within(DEPARTURE + 8, 10).is_some());
}

/// IN-T22: a place under a State keeps a mute vessel waiting until it names itself, and a wanted
/// character until its navy has seen to it.
#[test]
fn a_state_keeps_a_mute_vessel_out() {
    let policy = source().sources.interception.as_ref().unwrap();
    let state_of = |place: EntityId| policy.territories.get(&place).and_then(|at| at.state);
    for wanted in [false, true] {
        let mut voyage = Voyage::patrolled(false);
        voyage.transponder(DEPARTURE, false);
        let jumped = voyage.jump(|place| {
            state_of(place)
                .is_some_and(|state| policy.navy.as_ref().unwrap().fleets.contains_key(&state))
        });
        let held = (jumped..jumped + 5_000)
            .find(|tick| {
                voyage.kernel.advance_to(*tick).unwrap();
                voyage.kept_out(*tick)
            })
            .expect("kept out");
        voyage.kernel.advance_to(held + 50).unwrap();
        assert!(voyage.kept_out(held + 50));
        assert_eq!(voyage.kernel.moored_at(voyage.vessel), None);
        if wanted {
            for place in policy.territories.values().filter_map(|at| at.state) {
                voyage.want(held + 50, place, 5_000);
            }
        }
        voyage.transponder(held + 50, true);
        let stopped = voyage.attack_within(held + 50, 10);
        assert_eq!(stopped.is_some(), wanted);
        if let Some(since) = stopped {
            assert_eq!(voyage.kernel.moored_at(voyage.vessel), None);
            voyage
                .resolve(since, Outcome::Surrendered, Damage::default())
                .unwrap();
        }
        voyage.kernel.advance_to(held + 70).unwrap();
        assert!(voyage.kernel.moored_at(voyage.vessel).is_some());
    }
}

/// IN-T23: a place without a State takes a mute vessel.
#[test]
fn a_council_takes_a_mute_vessel() {
    let policy = source().sources.interception.as_ref().unwrap();
    let mut voyage = Voyage::patrolled(false);
    voyage.transponder(DEPARTURE, false);
    let jumped = voyage.jump(|place| {
        let place = policy.territories.get(&place);
        place.is_some_and(|at| at.state.is_none())
    });
    let docked = (jumped..jumped + 5_000).any(|tick| {
        voyage.kernel.advance_to(tick).unwrap();
        assert!(!voyage.kept_out(tick));
        voyage.kernel.moored_at(voyage.vessel).is_some()
    });
    assert!(docked);
}

/// IN-T24: every State has a navy with its fleet, and a mute vessel is found less often.
#[test]
fn every_navy_serves_its_state() {
    let policy = source().sources.interception.as_ref().unwrap();
    let navy = policy.navy.as_ref().unwrap();
    let navies = source().sources.world["organisation"].rows.iter();
    let count = navies.filter(|row| row["type"] == "marine").count();
    assert_eq!(navy.fleets.len(), count);
    let states = source().sources.world["organisation"].rows.iter();
    let states = states.filter(|row| row["type"] == "etat").count();
    assert_eq!(count, states);
    assert!(navy.fleets.values().all(|fleet| !fleet.is_empty()));
    let states: Vec<_> = policy
        .territories
        .values()
        .filter_map(|at| at.state)
        .collect();
    assert!(navy.fleets.keys().all(|state| states.contains(state)));
    assert!(navy.silent < navy.seen);
}

/// IN-T25: an empty hold is attacked like a full one, and giving up then costs nothing.
#[test]
fn an_empty_hold_is_attacked_and_loses_nothing() {
    let mut voyage = Voyage::at_berth(1000, false);
    voyage.order_clearance(DEPARTURE).unwrap();
    let since = voyage.attack_within(DEPARTURE, 30).expect("an attack");
    let held = voyage.balance(voyage.player);
    voyage
        .resolve(since + 1, Outcome::Surrendered, Damage::default())
        .unwrap();
    let aftermath = voyage.aftermath(since + 1).expect("an aftermath");
    assert_eq!(aftermath.outcome, Outcome::Surrendered);
    assert!(aftermath.lost.is_empty());
    assert_eq!(voyage.balance(voyage.player), held);
}

/// The contracts of the starting world, taken by a player who goes back to the bridge.
impl Voyage {
    fn order_departure(&mut self, tick: u64, destination: String) -> Result<(), String> {
        self.order_slow_departure(tick, destination, 9_810)
    }

    fn order_slow_departure(
        &mut self,
        tick: u64,
        destination: String,
        acceleration_mm_s2: i64,
    ) -> Result<(), String> {
        self.submit(
            tick,
            IntentBody::DepartureOrder {
                destination,
                acceleration_mm_s2,
            },
        )
    }

    /// The request of the hunt offered at `station`, with what it hunts.
    fn hunt_at(&self, station: EntityId) -> Option<(EntityId, kernel::Hunt)> {
        self.kernel
            .quests()
            .requests()
            .filter(|(_, request)| request.station == station)
            .find_map(|(id, request)| Some((id, request.hunt?)))
    }

    /// No pirate around, but a hunting contract accepted at the berth.
    fn hunting() -> (Self, EntityId, kernel::Hunt) {
        Self::hunting_under(|_| {})
    }

    /// The same in a world with other policies.
    fn hunting_under(change: impl Fn(&mut Policies)) -> (Self, EntityId, kernel::Hunt) {
        let kernel = world_under(|policies| {
            everywhere(0)(policies.interception.as_mut().unwrap());
            change(policies);
        });
        let mut voyage = Self::aboard(kernel, false);
        let (_, berth, _) = moored();
        let (request, hunt) = voyage.hunt_at(berth).expect("a hunt offered");
        let module = voyage.kernel.port_public_hall(berth);
        for present in [true, false] {
            voyage
                .submit(
                    DEPARTURE,
                    IntentBody::StationPresence {
                        module,
                        x_mm: 1000,
                        y_mm: 1000,
                        armed: false,
                        present,
                    },
                )
                .unwrap();
            if present {
                voyage
                    .submit(DEPARTURE, IntentBody::QuestAccept { request: request.0 })
                    .unwrap();
            }
        }
        voyage.reach_bridge(DEPARTURE);
        (voyage, request, hunt)
    }

    fn stage(&self, request: EntityId) -> kernel::QuestStage {
        self.kernel.quests().request(request).unwrap().stage
    }

    fn band_of(&self, attacker: EntityId) -> EntityId {
        let policy = source().sources.interception.as_ref().unwrap();
        let mut attackers = policy.attackers.iter();
        attackers.find(|at| at.vessel == attacker).unwrap().band
    }
}

/// IN-T26: a vessel that leaves for an ordinary flight meets pirates like one that clears its berth.
#[test]
fn an_ordinary_flight_meets_pirates_at_its_departure() {
    let mut voyage = Voyage::at_berth(1000, false);
    let destination = voyage.elsewhere();
    voyage.order_departure(DEPARTURE, destination).unwrap();
    assert!(voyage.attack_within(DEPARTURE, 30).is_some());
}

/// IN-T27: the band of an accepted hunt attacks its hunter for sure at the place named; driven
/// away, it fulfils the contract, which stays open when the vessel only escapes.
#[test]
fn a_hunted_band_attacks_its_hunter_and_pays_the_contract() {
    for outcome in [Outcome::Repelled, Outcome::Escaped] {
        let (mut voyage, request, hunt) = Voyage::hunting();
        let state = voyage.payer();
        let Some(kernel::QuestReward::Sum(sum)) = voyage.kernel.quest_reward(request) else {
            panic!("a sum");
        };
        let jumped = voyage.jump(|place| place == hunt.place);
        let since = voyage.attack_within(jumped, 5_000).expect("the band");
        let view = voyage.kernel.interception_of(voyage.player, since).unwrap();
        assert_eq!(voyage.band_of(view.encounter.unwrap().attacker), hunt.band);
        let held = (voyage.balance(voyage.player), voyage.balance(state));
        voyage
            .resolve(since + 1, outcome, Damage::default())
            .unwrap();
        let earned = voyage.balance(voyage.player) - held.0;
        if outcome == Outcome::Repelled {
            let (_, _, bounty) = voyage.aftermath(since + 1).unwrap().bounty.unwrap();
            assert_eq!(earned, bounty + i64::try_from(sum).unwrap() * 1000);
            assert_eq!(held.1 - voyage.balance(state), earned);
            assert_eq!(voyage.stage(request), kernel::QuestStage::Delivered);
        } else {
            assert_eq!(earned, 0);
            assert_eq!(voyage.stage(request), kernel::QuestStage::Accepted);
        }
    }
}

/// IN-T28: a hunter who flies there without a jump meets the band long enough before the arrival to
/// fly on once it is over.
#[test]
fn a_hunted_band_meets_a_flight_before_its_arrival() {
    let (mut voyage, _, hunt) = Voyage::hunting();
    let mut docks = voyage.kernel.docks().into_iter();
    let destination = docks.find(|(place, _, _)| *place == hunt.place).unwrap().1;
    // Slow enough to leave time for the whole encounter on the way.
    voyage
        .order_slow_departure(DEPARTURE, destination, 2_000)
        .unwrap();
    let met = (DEPARTURE + 1..DEPARTURE + 60_000)
        .step_by(5)
        .find(|&tick| {
            voyage.kernel.advance_to(tick).unwrap();
            voyage.under_attack(tick) || voyage.kernel.moored_at(voyage.vessel) == Some(hunt.place)
        });
    let view = voyage.kernel.interception_of(voyage.player, met.unwrap());
    let until = view.unwrap().encounter.expect("the band").until;
    assert_eq!(voyage.kernel.moored_at(voyage.vessel), None);
    let policy = source().sources.interception.as_ref().unwrap();
    let over = until + u64::from(policy.onward);
    voyage.kernel.advance_to(over - 1).unwrap();
    assert_eq!(voyage.kernel.moored_at(voyage.vessel), None);
}

/// IN-T30: an attacker is seen coming: neither pirates nor a navy open fire before they are in
/// range, and the vessel then has to hold out as long as announced.
#[test]
fn an_attacker_is_seen_before_it_is_in_range() {
    let policy = source().sources.interception.as_ref().unwrap();
    let mut voyage = Voyage::at_berth(1000, false);
    let destination = voyage.elsewhere();
    voyage.order_departure(DEPARTURE, destination).unwrap();
    let since = voyage.attack_within(DEPARTURE, 30).unwrap();
    let view = voyage.kernel.interception_of(voyage.player, since).unwrap();
    let met = view.encounter.unwrap();
    let contact = met.since + u64::from(policy.approach);
    assert!(contact > met.since);
    assert_eq!(view.contact, Some(contact));
    assert_eq!(met.until, contact + u64::from(policy.duration));
}

/// IN-T29: only a State asks for a hunt, around one of its own places.
#[test]
fn a_state_asks_for_hunts_around_its_places() {
    let voyage = Voyage::at_berth(0, false);
    let policy = source().sources.interception.as_ref().unwrap();
    let state = |place| policy.territories.get(&place).and_then(|at| at.state);
    let hunts: Vec<_> = voyage
        .kernel
        .quests()
        .requests()
        .filter_map(|(_, request)| Some((request.station, request.hunt?)))
        .collect();
    assert!(!hunts.is_empty());
    for (station, hunt) in hunts {
        assert!(state(station).is_some());
        assert_eq!(state(station), state(hunt.place));
        assert!(policy.attackers.iter().any(|known| known.band == hunt.band));
    }
}

/// IN-T31: the State whose hunting contract is fulfilled trusts its hunter more than the other
/// clients do; a hunter who only escapes gains nothing.
#[test]
fn a_fulfilled_hunt_raises_the_trust_of_its_state() {
    for outcome in [Outcome::Repelled, Outcome::Escaped] {
        let (mut voyage, _, hunt) = Voyage::hunting_under(|policies| {
            let reputation = policies.reputation.as_mut().unwrap();
            let points = reputation.repelled.everywhere + 1;
            reputation.tiers = vec![Tier { payment: 0, points }];
        });
        let state = voyage.payer();
        let jumped = voyage.jump(|place| place == hunt.place);
        let since = voyage.attack_within(jumped, 5_000).expect("the band");
        voyage
            .resolve(since + 1, outcome, Damage::default())
            .unwrap();
        // Long enough for the State to publish contracts of its own.
        voyage.kernel.advance_to(since + 600).unwrap();
        let kernel = &voyage.kernel;
        let mut seen = [false; 2];
        for (place, _, _) in kernel.docks() {
            for offer in kernel.local_delivery_contracts(place) {
                if offer.status != kernel::ContractStatus::Available {
                    continue;
                }
                let own = kernel.delivery_issuer(offer.contract) == Some(state);
                seen[usize::from(own)] = true;
                assert_eq!(
                    kernel.is_contract_reserved(voyage.player, offer.contract),
                    !(own && outcome == Outcome::Repelled)
                );
            }
        }
        assert_eq!(seen, [true; 2]);
    }
}

/// IN-T32: a vessel may jump away while its attacker is still out of range, and not after; it
/// leaves with its cargo and earns nothing.
#[test]
fn a_vessel_jumps_away_before_the_attacker_is_in_range() {
    for approach in [1, 5_000] {
        let mut voyage = Voyage::under(
            |policy| {
                everywhere(1000)(policy);
                policy.approach = approach;
                policy.duration = 5_000;
            },
            true,
        );
        voyage.order_clearance(DEPARTURE).unwrap();
        let since = voyage.attack_within(DEPARTURE, 30).expect("an attack");
        let (cargo, held) = (voyage.cargo(), voyage.balance(voyage.player));
        let destination = voyage.elsewhere();
        let mut refusal = String::new();
        let left = (since + 1..since + 400).find(|&tick| {
            voyage.kernel.advance_to(tick).unwrap();
            let order = IntentBody::JumpOrder {
                destination: destination.clone(),
                overdrive_pct: 100,
                orbit: None,
            };
            let answer = voyage.submit(tick, order);
            refusal = answer.clone().err().unwrap_or(refusal.clone());
            answer.is_ok()
        });
        if approach == 1 {
            assert_eq!(left, None);
            assert_eq!(refusal, "interception.in_range");
            continue;
        }
        let left = left.expect("a jump");
        assert_ne!(refusal, "interception.in_range");
        voyage.kernel.advance_to(left + 1).unwrap();
        assert!(!voyage.under_attack(left + 1));
        let aftermath = voyage.aftermath(left + 1).expect("an aftermath");
        assert_eq!(aftermath.outcome, Outcome::Escaped);
        assert!(aftermath.bounty.is_none() && aftermath.lost.is_empty());
        assert_eq!(
            (voyage.cargo(), voyage.balance(voyage.player)),
            (cargo, held)
        );
    }
}

/// Pirates that wait near a place, joined by the player.
impl Voyage {
    /// The vessel emerges near a place where pirates wait, its transponder on or off.
    fn near_pirates(change: impl Fn(&mut InterceptionPolicy), on: bool) -> (Self, EntityId, u64) {
        let mut voyage = Self::under(
            |policy| {
                everywhere(0)(policy);
                change(policy);
            },
            false,
        );
        let policy = source().sources.interception.as_ref().unwrap();
        let (_, berth, _) = moored();
        let docks: Vec<_> = voyage.kernel.docks().iter().map(|dock| dock.0).collect();
        let (pirates, place) = policy
            .attackers
            .iter()
            .find_map(|at| match voyage.kernel.vessel_state(at.vessel) {
                Ok(kernel::VesselState::Holding { station })
                    if station != berth && docks.contains(&station) =>
                {
                    Some((at.vessel, station))
                }
                _ => None,
            })
            .expect("pirates that wait");
        if !on {
            voyage.transponder(DEPARTURE, false);
        }
        let jumped = voyage.jump(|to| to == place);
        let there = (jumped..jumped + 20_000)
            .find(|&tick| {
                voyage.kernel.advance_to(tick).unwrap();
                voyage.seen(tick).is_some()
            })
            .expect("pirates on the radar");
        (voyage, pirates, there)
    }

    fn blips(&self, tick: u64) -> Vec<kernel::Blip> {
        let at = i64::try_from(tick).unwrap() * 60_000;
        match self.kernel.radar(self.player, at) {
            kernel::RadarImage::On { blips } => blips,
            _ => Vec::new(),
        }
    }

    /// The registration of the pirates the radar shows, their band known.
    fn seen(&self, tick: u64) -> Option<String> {
        let mut blips = self.blips(tick).into_iter();
        Some(blips.find(|blip| !blip.band.is_empty())?.registration)
    }

    fn join(&mut self, tick: u64, registration: String) -> Result<(), String> {
        self.submit(
            tick,
            IntentBody::VesselJoin {
                registration,
                acceleration_mm_s2: 9_810,
            },
        )
    }

    /// Joins the pirates seen at `there`; the tick from which something comes of it.
    fn meet(&mut self, there: u64) -> u64 {
        let registration = self.seen(there).unwrap();
        self.join(there, registration).expect("a rendezvous");
        (there..there + 5_000)
            .find(|&tick| {
                self.kernel.advance_to(tick).unwrap();
                let ended = self.aftermath(tick).map(|aftermath| aftermath.ended);
                self.under_attack(tick) || ended.is_some_and(|ended| ended >= there)
            })
            .expect("a meeting")
    }
}

/// IN-T33: the radar names the band of the pirates (`Voyage::seen`); joined by a vessel whose
/// transponder is off, they are at once in range and hold their fire for the time of the surprise.
/// A second bounty for the same band waits for the respite.
#[test]
fn pirates_joined_unrecognised_are_taken_by_surprise() {
    let policy = source().sources.interception.as_ref().unwrap();
    let (mut voyage, pirates, there) = Voyage::near_pirates(|policy| policy.flees = 1000, false);
    let mut bounties = Vec::new();
    let mut from = there;
    for _ in 0..2 {
        let since = voyage.meet(from);
        let view = voyage.kernel.interception_of(voyage.player, since).unwrap();
        let met = view.encounter.expect("the pirates");
        assert_eq!(met.attacker, pirates);
        assert_eq!(view.contact, Some(met.since));
        let fires = met.since + u64::from(policy.surprise);
        assert_eq!(met.fires, Some(fires));
        assert_eq!(met.until, fires + u64::from(policy.duration));
        voyage
            .resolve(since + 1, Outcome::Repelled, Damage::default())
            .unwrap();
        bounties.push(voyage.aftermath(since + 1).unwrap().bounty);
        // It came for them, not for a dock: it stays adrift there, where the pirates still wait.
        from = since + 2;
        voyage.kernel.advance_to(from).unwrap();
        assert_eq!(
            voyage.kernel.vessel_state(voyage.vessel),
            Ok(kernel::VesselState::Adrift)
        );
    }
    assert_eq!(bounties[1], None);
}

/// IN-T34: pirates who recognise the vessel that comes to them fight at once, or leave for another
/// station.
#[test]
fn pirates_who_see_a_vessel_come_fight_or_leave() {
    for flees in [0, 1000] {
        let (mut voyage, pirates, there) =
            Voyage::near_pirates(|policy| policy.flees = flees, true);
        let met = voyage.meet(there);
        let view = voyage.kernel.interception_of(voyage.player, met).unwrap();
        if flees == 0 {
            let open = view.encounter.expect("a fight");
            assert_eq!(open.fires, Some(open.since));
        } else {
            assert_eq!(view.encounter, None);
            assert_eq!(view.aftermath.unwrap().outcome, Outcome::Fled);
            assert!(matches!(
                voyage.kernel.vessel_state(pirates),
                Ok(kernel::VesselState::InFlight { .. })
            ));
            voyage.kernel.advance_to(met + 5_000).unwrap();
        }
    }
}

/// What a vessel shows of itself (specs/noyau/interception.md, section 3 ter).
impl Voyage {
    /// Cuts the transponder, the radar and the thrust of a flight.
    fn hide(&mut self, tick: u64) {
        self.transponder(tick, false);
        self.radar(tick, false);
        self.thrust(tick, 0);
    }

    fn radar(&mut self, tick: u64, on: bool) {
        self.submit(tick, IntentBody::RadarSet { on })
            .expect("switched");
    }

    fn thrust(&mut self, tick: u64, setpoint: i64) {
        let manual = Some(kernel::ManualCommand {
            setpoint,
            backward: false,
        });
        self.submit(tick, IntentBody::ThrustCommand { manual })
            .expect("commanded");
    }

    /// When the vessel is to be kept off the ground, once its pilot is told.
    fn ground(&self, tick: u64) -> Option<i64> {
        match self.kernel.pilot_view(self.player, time_of(tick)) {
            PilotView::On(image) => image.ground_ms,
            _ => None,
        }
    }

    fn damaged(&self, tick: u64) -> Option<(Damage, u64)> {
        self.kernel.interception_of(self.player, tick)?.damage
    }

    fn signature(&self, tick: u64) -> u32 {
        self.kernel
            .interception_of(self.player, tick)
            .map_or(100, |view| view.signature)
    }

    /// On an ordinary flight from `departure`, for a loaded vessel.
    fn leaving(departure: u64, change: impl Fn(&mut InterceptionPolicy)) -> Self {
        let mut voyage = Self::under(change, true);
        let destination = voyage.elsewhere();
        voyage.kernel.advance_to(departure).unwrap();
        voyage.order_departure(departure, destination).unwrap();
        voyage
    }
}

/// IN-T36: a vessel that cuts its engines, its transponder and its radar divides the danger of a
/// departure by four; one that cuts nothing runs the danger of the place.
#[test]
fn a_vessel_that_shows_nothing_divides_the_danger_by_four() {
    let attacked = |departure: u64, hidden: bool, chance: u32| {
        let mut voyage = Voyage::leaving(departure, |policy| {
            everywhere(chance)(policy);
            policy.loses_track = 0;
            policy.navy.as_mut().unwrap().silent = 0;
        });
        assert_eq!(voyage.signature(departure), 100);
        if hidden {
            voyage.hide(departure);
            assert_eq!(voyage.signature(departure), 25);
        }
        voyage.attack_within(departure, 60).is_some()
    };
    let departure = (DEPARTURE..DEPARTURE + 40)
        .step_by(4)
        .find(|departure| attacked(*departure, false, 240))
        .expect("a departure in danger");
    // The highest chance of the place that brings nobody: what the draw of the departure asks.
    let (mut quiet, mut met) = (0, 240);
    while met - quiet > 1 {
        let middle = (quiet + met) / 2;
        if attacked(departure, false, middle) {
            met = middle;
        } else {
            quiet = middle;
        }
    }
    assert!(!attacked(departure, true, quiet * 4));
    assert!(attacked(departure, true, quiet * 4 + 1));
}

/// IN-T37: a radar that only listens names the vessels whose transponder is on, and never tells
/// of the pirates before they are in range.
#[test]
fn a_radar_that_listens_does_not_see_pirates_come() {
    let policy = source().sources.interception.as_ref().unwrap();
    let approach = u64::from(policy.approach);
    let mut voyage = Voyage::leaving(DEPARTURE, everywhere(1000));
    let since = voyage.attack_within(DEPARTURE, 30).expect("an attack");
    let mut blind = Voyage::leaving(DEPARTURE, everywhere(1000));
    blind.radar(DEPARTURE, false);
    assert!(
        blind
            .kernel
            .interception_of(blind.player, DEPARTURE)
            .is_some_and(|view| view.passive)
    );
    let contact = blind.attack_within(DEPARTURE, 60).expect("an attack");
    let open = |voyage: &Voyage, tick| {
        let view = voyage.kernel.interception_of(voyage.player, tick);
        view.and_then(|view| view.encounter)
    };
    assert_eq!(open(&blind, contact).unwrap().since + approach, contact);
    assert!(contact >= since + approach);

    let (mut near, _, there) = Voyage::near_pirates(|_| {}, true);
    let before = near.blips(there);
    near.radar(there, false);
    let heard = near.blips(there);
    assert!(before.iter().any(|blip| !blip.band.is_empty()));
    assert!(heard.len() < before.len());
    assert!(heard.iter().all(|blip| blip.band.is_empty()));
}

/// IN-T38: pirates on their way may lose a vessel that cuts everything before they are in range;
/// not one whose engines still burn.
#[test]
fn a_vessel_that_hides_in_time_may_be_lost() {
    for (loses_track, cuts_thrust) in [(1000, true), (0, true), (1000, false)] {
        let mut voyage = Voyage::leaving(DEPARTURE, |policy| {
            everywhere(1000)(policy);
            policy.loses_track = loses_track;
        });
        let since = voyage.attack_within(DEPARTURE, 30).expect("an attack");
        let view = voyage.kernel.interception_of(voyage.player, since).unwrap();
        let contact = view.contact.unwrap();
        let cargo = voyage.cargo();
        voyage.hide(since + 1);
        if !cuts_thrust {
            voyage.thrust(since + 1, 5_000);
        }
        voyage.kernel.advance_to(contact - 1).unwrap();
        assert!(!voyage.under_attack(contact - 1));
        voyage.kernel.advance_to(contact).unwrap();
        let lost = loses_track == 1000 && cuts_thrust;
        assert_eq!(voyage.under_attack(contact), !lost);
        let outcome = voyage.aftermath(contact).map(|told| told.outcome);
        assert_eq!(outcome, lost.then_some(Outcome::Lost));
        assert_eq!(voyage.cargo(), cargo);
    }
}

/// IN-T39: a navy that finds a mute vessel summons it to name itself; its commander owes a fine
/// past the time given, and nothing before.
#[test]
fn a_mute_vessel_is_summoned_then_fined() {
    let policy = source().sources.interception.as_ref().unwrap();
    let navy = policy.navy.as_ref().unwrap();
    for obeys in [true, false] {
        let mut voyage = Voyage::leaving(DEPARTURE, |policy| {
            everywhere(0)(policy);
            policy.navy.as_mut().unwrap().silent = 1000;
        });
        let (state, held) = (voyage.payer(), voyage.balance(voyage.player));
        voyage.transponder(DEPARTURE, false);
        let view = |voyage: &Voyage, tick| voyage.kernel.interception_of(voyage.player, tick);
        let summoned = (DEPARTURE..DEPARTURE + 30)
            .find(|&tick| {
                voyage.kernel.advance_to(tick).unwrap();
                view(&voyage, tick).unwrap().summons.is_some()
            })
            .expect("a summons");
        let (name, until) = view(&voyage, summoned).unwrap().summons.unwrap();
        assert_eq!(until, summoned + u64::from(navy.answer));
        let snapshot = voyage.kernel.snapshot(summoned).unwrap();
        let log = voyage.kernel.fact_log().clone();
        let restored = Kernel::restore(&snapshot, log.clone(), log.head()).unwrap();
        assert_eq!(
            restored.interception_of(voyage.player, summoned),
            view(&voyage, summoned)
        );
        if obeys {
            voyage.transponder(until - 1, true);
        }
        voyage.kernel.advance_to(until).unwrap();
        let told = view(&voyage, until);
        if obeys {
            assert!(told.is_none_or(|view| view.summons.is_none() && view.fined.is_none()));
            assert_eq!(voyage.balance(voyage.player), held);
            continue;
        }
        let paid = navy.fine.min(held);
        assert_eq!(told.unwrap().fined, Some((name, navy.fine, paid)));
        assert_eq!(voyage.balance(voyage.player), held - paid);
        assert_eq!(voyage.kernel.fines_owed(voyage.player), navy.fine - paid);
        assert!(voyage.balance(state) >= paid);
        assert!(!voyage.under_attack(until));
    }
}

/// IN-T40: the automatic approach that follows a jump burns the engines, unless the vessel sends
/// nothing: it then glides unseen.
#[test]
fn an_approach_is_quiet_for_a_vessel_that_sends_nothing() {
    let mut voyage = Voyage::at_berth(0, false);
    let jumped = voyage.jump(|_| true) + 1;
    voyage.kernel.advance_to(jumped).unwrap();
    assert_eq!(voyage.signature(jumped), 100);
    voyage.transponder(jumped, false);
    assert_eq!(voyage.signature(jumped), 70);
    voyage.radar(jumped, false);
    assert_eq!(voyage.signature(jumped), 25);
}

/// PM-T11 and PM-T12 (specs/noyau/pilotage-auto-manuel.md, section 4.5): a pilot who lets the
/// vessel drift towards a body is told of it for the notice of a braking, then the vessel saves
/// itself at the cost of its engines, which the crew repairs.
#[test]
fn a_vessel_drifting_to_the_ground_brakes_and_damages_its_engines() {
    const CUT: u64 = DEPARTURE + 20;
    const NOTICE_MS: i64 = 720_000;
    // A place that turns with its body stands on the ground.
    let (_, berth, _) = moored();
    let world = Voyage::under(everywhere(0), true);
    let places = world.kernel.docks().into_iter();
    let grounds: Vec<String> = places
        .filter(|(place, _, _)| *place != berth)
        .filter(|(place, _, _)| matches!(world.kernel.stand(*place), Some((false, _, _))))
        .map(|(_, name, _)| name)
        .collect();
    // Some ways, cut short, miss the body: the first that meets it is watched.
    let falling = |name: String| {
        let mut voyage = Voyage::under(everywhere(0), true);
        voyage.kernel.advance_to(DEPARTURE).unwrap();
        voyage.order_departure(DEPARTURE, name).ok()?;
        voyage.kernel.advance_to(CUT).unwrap();
        voyage.submit(CUT, IntentBody::NavReset).ok()?;
        let told = (CUT + 1..CUT + 100).find(|tick| {
            voyage.kernel.advance_to(*tick).unwrap();
            voyage.ground(*tick).is_some()
        })?;
        Some((voyage, told))
    };
    let (mut voyage, told) = grounds.into_iter().find_map(falling).expect("no ground");

    let at = voyage.ground(told).unwrap();
    assert!((1..=NOTICE_MS).contains(&(at - time_of(told))));
    let braked = (told + 1..=told + 20)
        .find(|tick| {
            voyage.kernel.advance_to(*tick).unwrap();
            assert!(voyage.ground(*tick).is_none_or(|same| same == at));
            voyage.damaged(*tick).is_some()
        })
        .expect("no braking");
    assert!(time_of(braked) <= at && voyage.ground(braked).is_none());
    let (damage, repaired) = voyage.damaged(braked).unwrap();
    assert!(damage.propulsion && !damage.turret && !damage.radar);
    voyage.kernel.advance_to(repaired).unwrap();
    assert!(voyage.damaged(repaired).is_none());
}
