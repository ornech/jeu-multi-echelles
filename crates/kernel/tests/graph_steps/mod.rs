//! Steps of `graphe_de_pont.feature`: a graph of rooms and doors with one cost each, and the
//! length of the way between two rooms. Only the routing rule is covered here.

use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use kernel::{DeckDoor, DeckPiece, DeckPlan, route};

use crate::KernelWorld;

/// The graph of the scenario and the last length computed.
#[derive(Debug)]
pub struct Deck {
    plan: DeckPlan,
    length: Option<Option<u64>>,
}

impl Default for Deck {
    fn default() -> Self {
        Deck {
            plan: DeckPlan {
                hull: [1, 1],
                pieces: Vec::new(),
                doors: Vec::new(),
                exterior_doors: Vec::new(),
            },
            length: None,
        }
    }
}

fn table(step: &Step) -> impl Iterator<Item = &[String]> {
    step.table
        .iter()
        .flat_map(|t| t.rows.iter().skip(1).map(Vec::as_slice))
}

fn between(text: &str) -> [String; 2] {
    let (a, b) = text
        .split_once(',')
        .expect("two rooms separated by a comma");
    [a.to_string(), b.to_string()]
}

#[given("une classe de vaisseau dont le graphe de pont est")]
fn rooms(world: &mut KernelWorld, step: &Step) {
    world.deck.plan.pieces = table(step)
        .map(|row| DeckPiece {
            piece: row[0].clone(),
            kind: row[1].clone(),
            rect: [0, 0, 1, 1],
            category: None,
            private_to_captain: false,
        })
        .collect();
}

#[given("ces portes du graphe")]
fn doors(world: &mut KernelWorld, step: &Step) {
    world.deck.plan.doors = table(step)
        .map(|row| DeckDoor {
            between: between(&row[0]),
            rect: [0, 0, 1, 1],
            cost_mm: row[1].parse().expect("a cost in millimetres"),
        })
        .collect();
}

#[given(expr = "la porte {string} coûte {int} millimètres")]
fn door_cost(world: &mut KernelWorld, door: String, cost: u64) {
    let pair = between(&door);
    let found = world.deck.plan.doors.iter_mut().find(|d| d.between == pair);
    found.expect("the door exists").cost_mm = cost;
}

fn compute(world: &mut KernelWorld, from: &str, to: &str, closed: &[String]) {
    world.deck.length = Some(route(&world.deck.plan, from, to, closed));
}

#[when(expr = "la route de {string} à {string} est calculée")]
fn computed(world: &mut KernelWorld, from: String, to: String) {
    compute(world, &from, &to, &[]);
}

#[when(expr = "la route de {string} à {string} est calculée en fermant le genre {string}")]
fn computed_closed(world: &mut KernelWorld, from: String, to: String, genre: String) {
    compute(world, &from, &to, &[genre]);
}

#[then(expr = "sa longueur est de {int} millimètres")]
fn length(world: &mut KernelWorld, expected: u64) {
    assert_eq!(world.deck.length, Some(Some(expected)));
}

#[then("aucune route n'existe")]
fn no_route(world: &mut KernelWorld) {
    assert_eq!(world.deck.length, Some(None));
}
