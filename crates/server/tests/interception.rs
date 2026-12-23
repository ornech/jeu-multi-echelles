//! Pirates' interception on the starting world (`specs/noyau/interception.md`, IN-T01 to IN-T11).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{
    Cargo, Damage, EntityId, FactPayload, Intent, IntentBody, InterceptionPolicy, Kernel, Outcome,
    PilotView, Rest,
};
use world::starting::StartingWorld;

const DEPARTURE: u64 = 10;
/// A container put aboard by the test: the vessel starts without any.
const CONTAINER: EntityId = EntityId(990_000_000);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn source() -> &'static StartingWorld {
    static WORLD: OnceLock<StartingWorld> = OnceLock::new();
    WORLD.get_or_init(|| world::starting::load(&root()).expect("the starting world loads"))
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
        .collect();
    let layouts = source
        .layouts
        .places()
        .map(|place| {
            let layout = source.layouts.layout(place).unwrap().unwrap();
            (place, places::GENERATOR_VERSION.to_owned(), layout)
        })
        .collect();
    let mut policy = source.sources.interception.clone().expect("the policy");
    change(&mut policy);
    let mut objects = source.objects.clone();
    objects.push(container_aboard());
    let mut kernel = Kernel::from_genesis("r1", definitions).unwrap();
    kernel
        .import_zero_state_with_layouts(
            objects,
            source.sources.crew_max_hp,
            source.sources.needs,
            Some(policy),
            layouts,
        )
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
        let kernel = world_with(change);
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
        for piece in view.plan.pieces {
            let room = piece.piece.clone();
            let _ = voyage.submit(0, IntentBody::RoomMove { room });
            if voyage.kernel.pilot_view(player, 0) != PilotView::Unavailable {
                break;
            }
        }
        assert_ne!(voyage.kernel.pilot_view(player, 0), PilotView::Unavailable);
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

/// IN-T02: an empty hold, a chance of zero or an absent player attracts nobody.
#[test]
fn an_empty_hold_or_an_absent_player_attracts_nobody() {
    for (chance, loaded, away) in [(1000, false, false), (0, true, false), (1000, true, true)] {
        let mut voyage = Voyage::at_berth(chance, loaded);
        voyage.order_clearance(DEPARTURE).unwrap();
        if away {
            voyage
                .submit(DEPARTURE, IntentBody::Rest { rest: Rest::Away })
                .unwrap();
        }
        for tick in DEPARTURE..DEPARTURE + 30 {
            voyage.kernel.advance_to(tick).unwrap();
            assert!(!voyage.under_attack(tick), "{chance} {loaded} {away}");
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
    assert!(
        yielding
            .kernel
            .interception_of(yielding.player, since + 1)
            .is_none()
    );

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
    assert!(
        voyage
            .kernel
            .interception_of(voyage.player, repaired)
            .is_none()
    );
    // Still on the flight it was attacked on: only that one holds it back now.
    assert_eq!(
        voyage.order_clearance(repaired),
        Err("departure.in_flight".to_owned())
    );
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
