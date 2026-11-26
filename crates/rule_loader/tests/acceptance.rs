//! Acceptance tests of the rule loader: runs every `.feature` file under `tests/features/`.
//! Step definitions only edit the input file, call the public API and compare.

mod common;

use std::collections::BTreeMap;

use common::REFERENCE;
use cucumber::{World as _, given, then, when};
use rule_loader::{EvalError, Inputs, LoadError, RuleDefinition, evaluate, load};

#[derive(Debug, Default, cucumber::World)]
struct LoaderWorld {
    file: String,
    inputs: Inputs,
    loaded: Option<Result<RuleDefinition, LoadError>>,
    evaluated: Option<Result<Vec<(String, i64)>, EvalError>>,
}

impl LoaderWorld {
    /// Rewrites one field of the block that declares `name`.
    fn edit_block(&mut self, name: &str, field: &str, line: &str) {
        let start = self
            .file
            .find(&format!("name = \"{name}\"\n"))
            .expect("declared name");
        let (head, block) = self.file.split_at(start);
        let old = block
            .lines()
            .find(|l| l.starts_with(&format!("{field} = ")))
            .expect("field of the block");
        self.file = format!("{head}{}", block.replacen(old, line, 1));
    }
}

#[given("le fichier de règle de référence")]
fn reference(world: &mut LoaderWorld) {
    world.file = REFERENCE.to_owned();
}

#[given(regex = r"^l'étape « (\w+) » de ce fichier s'écrit « (.*) »$")]
fn step_reads(world: &mut LoaderWorld, name: String, expr: String) {
    world.edit_block(&name, "expr", &format!("expr = \"{expr}\""));
}

#[given(regex = r"^le paramètre « (\w+) » de ce fichier vaut (-?\d+)$")]
fn parameter_value(world: &mut LoaderWorld, name: String, value: i64) {
    world.edit_block(&name, "value", &format!("value = {value}"));
}

#[given(regex = r"^le paramètre « (\w+) » de ce fichier vaut le flottant (\d+\.\d+)$")]
fn parameter_float(world: &mut LoaderWorld, name: String, value: String) {
    world.edit_block(&name, "value", &format!("value = {value}"));
}

#[given(regex = r"^le paramètre « (\w+) » de ce fichier est provisoire sans remplacement$")]
fn provisional(world: &mut LoaderWorld, name: String) {
    world.edit_block(&name, "provisional", "provisional = true");
}

#[given(regex = r"^le paramètre « (\w+) » de ce fichier est provisoire, remplacé par « (.*) »$")]
fn provisional_replaced(world: &mut LoaderWorld, name: String, by: String) {
    world.edit_block(
        &name,
        "provisional",
        &format!("provisional = true\nreplaced_by = \"{by}\""),
    );
}

#[given(regex = r"^la table « (\w+) » associe \((\d+), (\d+)\) à (-?\d+)$")]
fn table_entry(world: &mut LoaderWorld, table: String, first: i64, second: i64, value: i64) {
    world
        .inputs
        .tables
        .entry(table)
        .or_default()
        .insert(vec![first, second], value);
}

#[when("le chargeur lit ce fichier")]
fn read(world: &mut LoaderWorld) {
    world.loaded = Some(load(&world.file));
}

#[when(regex = r"^le chargeur lit ce fichier et évalue la règle avec (.*)$")]
fn read_and_evaluate(world: &mut LoaderWorld, values: String) {
    read(world);
    let properties: BTreeMap<String, i64> = values
        .replace(" et ", ", ")
        .split(", ")
        .map(|pair| {
            let (name, value) = pair.split_once(" = ").expect("name = value");
            (name.to_owned(), value.parse().expect("integer"))
        })
        .collect();
    world.inputs.properties = properties;
    let rule = loaded(world);
    world.evaluated = Some(evaluate(rule, &world.inputs));
}

fn loaded(world: &LoaderWorld) -> &RuleDefinition {
    world
        .loaded
        .as_ref()
        .expect("the file was read")
        .as_ref()
        .expect("the file is accepted")
}

#[then("le fichier est chargé")]
fn accepted(world: &mut LoaderWorld) {
    loaded(world);
}

#[then(regex = r"^le fichier est refusé avec le motif « (\w+) »$")]
fn refused(world: &mut LoaderWorld, code: String) {
    let error = world
        .loaded
        .as_ref()
        .expect("the file was read")
        .as_ref()
        .expect_err("the file is refused");
    assert_eq!(error.cause.code(), code);
}

#[then(regex = r"^l'étape « (\w+) » vaut (-?\d+)$")]
fn step_value(world: &mut LoaderWorld, name: String, expected: i64) {
    let results = world
        .evaluated
        .as_ref()
        .expect("the rule was evaluated")
        .as_ref()
        .expect("the evaluation succeeds");
    let value = results.iter().find(|(step, _)| *step == name);
    assert_eq!(value.map(|(_, v)| *v), Some(expected));
}

#[then(regex = r"^l'évaluation échoue à l'étape « (\w+) » avec la cause « (\w+) »$")]
fn evaluation_fails(world: &mut LoaderWorld, name: String, code: String) {
    let error = world
        .evaluated
        .as_ref()
        .expect("the rule was evaluated")
        .as_ref()
        .expect_err("the evaluation fails");
    assert_eq!((error.step.as_str(), error.cause.code()), (&*name, &*code));
}

#[tokio::main]
async fn main() {
    let mut cli = cucumber::cli::Opts::<_, _, _, cucumber::cli::Empty>::parsed();
    if cli.tags_filter.is_none() && cli.re_filter.is_none() {
        cli.tags_filter = Some("not @wip".parse().expect("valid tag expression"));
    }
    LoaderWorld::cucumber()
        .fail_on_skipped()
        .with_cli(cli)
        .run_and_exit("tests/features")
        .await;
}
