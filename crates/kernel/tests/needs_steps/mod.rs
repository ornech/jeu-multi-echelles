//! Hunger, tiredness, sleep and recovery of the played character.
use crate::{KernelWorld, common, market_support};
use common::cabin::CAPTAIN;
use cucumber::{given, then, when};
use kernel::{Emitter, Intent, IntentBody, NeedBand, NeedsPolicy, Rest, TypeRef};

const HIT: &str = "character.projectile.hit";

#[given("un personnage joué, éveillé et rassasié")]
fn awake(world: &mut KernelWorld) {
    world.kernel = common::cabin::kernel_with_needs(NeedsPolicy {
        tired_uneasy: 100,
        tired_critical: 120,
        hunger_uneasy: 60,
        hunger_critical: 90,
        recovery: 10,
        coffee: 20,
        coffee_interval: 40,
        healing: 20,
        down: 24,
    });
    world.tick = 1;
    let types = [
        HIT,
        "character.meal.eaten",
        "character.rest.changed",
        "character.recovered",
    ]
    .map(market_support::fact_type);
    world
        .kernel
        .record_rules(1, types.into(), Vec::new())
        .unwrap();
    act(world, IntentBody::Rest { rest: Rest::Awake });
    assert_eq!(world.rejection, None);
}

#[given(expr = "il a perdu {int} points de vie")]
fn wounded(world: &mut KernelWorld, points: i64) {
    world
        .kernel
        .inject_source_fact(
            world.tick,
            Emitter::WorldEngine,
            TypeRef {
                name: HIT.into(),
                version: 1,
            },
            [
                ("attacker".into(), CAPTAIN.0 as i64),
                ("target".into(), CAPTAIN.0 as i64),
                ("vessel".into(), 1),
                ("place".into(), 1),
                ("hp_loss".into(), points),
            ]
            .into(),
        )
        .unwrap();
}

#[when(expr = "{int} ticks passent")]
fn wait(world: &mut KernelWorld, ticks: u64) {
    world.tick += ticks;
}

#[when("il mange à bord")]
fn eat(world: &mut KernelWorld) {
    act(world, IntentBody::MealEaten { coffee: false });
}

#[when("il boit un café à bord")]
fn drink(world: &mut KernelWorld) {
    act(world, IntentBody::MealEaten { coffee: true });
}

#[when("il s'endort")]
fn sleep(world: &mut KernelWorld) {
    act(world, IntentBody::Rest { rest: Rest::Asleep });
}

#[when("il se réveille")]
fn wake(world: &mut KernelWorld) {
    act(world, IntentBody::Rest { rest: Rest::Awake });
}

#[when("le joueur s'absente")]
fn leave(world: &mut KernelWorld) {
    act(world, IntentBody::Rest { rest: Rest::Away });
}

#[when("il se relève")]
fn stand(world: &mut KernelWorld) {
    act(world, IntentBody::Recover);
}

fn act(world: &mut KernelWorld, body: IntentBody) {
    let intent_id = format!("need-{}", world.kernel.fact_log().facts().len());
    world.rejection = world
        .kernel
        .submit_intent(
            world.tick,
            &Intent {
                intent_id,
                character: CAPTAIN,
                session_character: CAPTAIN,
                body,
            },
        )
        .err()
        .map(|error| error.reason());
}

#[then(regex = r"^sa faim est (\S+) et sa fatigue est (\S+)$")]
fn bands(world: &mut KernelWorld, hunger: String, tiredness: String) {
    let needs = world.kernel.needs_of(CAPTAIN, world.tick).unwrap();
    assert_eq!(
        (needs.hunger, needs.tiredness),
        (band(&hunger), band(&tiredness))
    );
}

#[then(regex = r"^ses jauges sont santé (\d+), faim (\d+) et sommeil (\d+)$")]
fn gauges(world: &mut KernelWorld, health: u32, satiety: u32, vigour: u32) {
    let needs = world.kernel.needs_of(CAPTAIN, world.tick).unwrap();
    assert_eq!(
        needs.gauges,
        kernel::Gauges {
            health,
            satiety,
            vigour
        }
    );
}

fn band(name: &str) -> NeedBand {
    match name {
        "nulle" => NeedBand::Fine,
        "gênante" => NeedBand::Uneasy,
        "critique" => NeedBand::Critical,
        other => panic!("unknown band {other}"),
    }
}

#[then("il n'est pas encore reposé")]
fn not_rested(world: &mut KernelWorld) {
    assert!(!world.kernel.needs_of(CAPTAIN, world.tick).unwrap().rested);
}

#[then("il est reposé")]
fn rested(world: &mut KernelWorld) {
    assert!(world.kernel.needs_of(CAPTAIN, world.tick).unwrap().rested);
}

#[then(expr = "il lui reste {int} points de vie")]
fn hit_points(world: &mut KernelWorld, points: u32) {
    assert_eq!(world.kernel.crew_hp(CAPTAIN), Some(points));
}

#[then(expr = "l'action est refusée pour {string}")]
fn refused(world: &mut KernelWorld, reason: String) {
    assert_eq!(world.rejection, Some(reason.as_str()));
}

#[then("l'action est acceptée")]
fn accepted(world: &mut KernelWorld) {
    assert_eq!(world.rejection, None);
}
