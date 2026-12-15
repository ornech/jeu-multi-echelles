//! Checks of a batch of definitions before anything is recorded
//! (specs/noyau/application-des-regles.md, section 3.2; definition-des-regles.md, section 4).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::rulebook::Reading;
use super::series;
use super::{
    Condition, Emitter, Expr, FactTypeDefinition, FieldKind, RuleDefinition, RuleType, Rulebook,
    TypeRef,
};
use crate::cargo::Cargo;
use crate::credit::Credit;
use crate::distress::Distress;
use crate::fact::OWN_SHAPE_TYPES;
use crate::flight::Flight;
use crate::rescue::Rescue;
use crate::supply::Supply;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmissionCause {
    UnhandledType,
    FieldsMismatch,
    EmitterNotEngine,
    VariableFromRule,
    UnresolvableRead,
    IncompatibleNature,
    TriggerCycle,
    VariableOwner,
    TypeWithoutEmitter,
    RuleVersion,
    TypeVersion,
    SeriesForbidden,
    SeriesNotConsumed,
    SeriesParameter,
    DuplicateName,
    /// Checked by the kernel, which knows what may have been deleted.
    SeriesPastDestroyed,
}

impl AdmissionCause {
    /// Error code of the specification.
    pub fn code(self) -> &'static str {
        match self {
            Self::UnhandledType => "type_non_traitable",
            Self::FieldsMismatch => "champs_non_conformes",
            Self::EmitterNotEngine => "emetteur_non_moteur",
            Self::VariableFromRule => "variable_apportee_par_une_regle",
            Self::UnresolvableRead => "lecture_non_resoluble",
            Self::IncompatibleNature => "nature_incompatible",
            Self::TriggerCycle => "cycle_de_declenchement",
            Self::VariableOwner => "proprietaire_de_variable",
            Self::TypeWithoutEmitter => "type_sans_emetteur",
            Self::RuleVersion => "version_de_regle",
            Self::TypeVersion => "version_de_type",
            Self::SeriesForbidden => "serie_interdite",
            Self::SeriesNotConsumed => "serie_type_non_lu",
            Self::SeriesParameter => "serie_parametre",
            Self::DuplicateName => "nom_en_double",
            Self::SeriesPastDestroyed => "serie_passe_detruit",
        }
    }
}

/// A refused batch: the cause, and the names it is about (variable, rule keys, type names).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionError {
    pub cause: AdmissionCause,
    pub names: Vec<String>,
}

/// What an accepted batch still deserves to be told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdmissionNotice {
    /// A rule reads a version of a type while a newer one exists.
    NewerTypeVersion {
        rule: String,
        fact_type: String,
        read: u32,
        newest: u32,
    },
    /// No rule reads any version of the type.
    TypeWithoutReader { fact_type: String },
}

/// Checks a batch together with the definitions already recorded.
pub fn admit(
    book: &Rulebook,
    types: &[FactTypeDefinition],
    rules: &[RuleDefinition],
) -> Result<Vec<AdmissionNotice>, AdmissionError> {
    let merged = merge(book, types, rules)?;
    for rule in merged.rules.values() {
        check_types(&merged, rule)?;
    }
    check_owners(&merged)?;
    for rule in merged.rules.values() {
        check_series(&merged, rule)?;
        check_reads(&merged, rule)?;
    }
    check_cycles(&merged)?;
    Ok(notices(&merged))
}

fn refusal(cause: AdmissionCause, names: &[&str]) -> AdmissionError {
    AdmissionError {
        cause,
        names: names.iter().map(|name| name.to_string()).collect(),
    }
}

/// The recorded definitions and the batch; refuses a version already taken.
fn merge(
    book: &Rulebook,
    types: &[FactTypeDefinition],
    rules: &[RuleDefinition],
) -> Result<Rulebook, AdmissionError> {
    let mut merged = book.clone();
    for definition in types {
        let name = definition.name.as_str();
        if OWN_SHAPE_TYPES.contains(&name) {
            return Err(refusal(AdmissionCause::UnhandledType, &[name]));
        }
        if definition.emitters.is_empty() {
            return Err(refusal(AdmissionCause::TypeWithoutEmitter, &[name]));
        }
        let id = (definition.name.clone(), definition.version);
        if merged.types.contains_key(&id) {
            return Err(refusal(AdmissionCause::TypeVersion, &[name]));
        }
        merged.insert_type(definition.clone());
    }
    for rule in rules {
        let taken = merged.rules.values().any(|other| {
            other.key == rule.key
                && (other.version == rule.version || other.entry_tick == rule.entry_tick)
        });
        if taken {
            return Err(refusal(AdmissionCause::RuleVersion, &[&rule.key]));
        }
        merged.insert_rule(rule.clone());
    }
    Ok(merged)
}

/// The definition of a type a rule cites, when a rule can handle it.
fn cited<'a>(
    book: &'a Rulebook,
    rule: &RuleDefinition,
    fact: &TypeRef,
) -> Result<&'a FactTypeDefinition, AdmissionError> {
    let refused = |cause| refusal(cause, &[&rule.key, &fact.name]);
    if OWN_SHAPE_TYPES.contains(&fact.name.as_str()) {
        return Err(refused(AdmissionCause::UnhandledType));
    }
    let definition = book
        .definition(fact)
        .ok_or_else(|| refused(AdmissionCause::TypeVersion))?;
    if definition
        .fields
        .values()
        .any(|kind| *kind != FieldKind::Integer)
    {
        return Err(refused(AdmissionCause::UnhandledType));
    }
    Ok(definition)
}

fn check_types(book: &Rulebook, rule: &RuleDefinition) -> Result<(), AdmissionError> {
    for fact in rule.consumes.iter().chain([&rule.trigger]) {
        cited(book, rule, fact)?;
    }
    for emission in &rule.emissions {
        let definition = cited(book, rule, &emission.fact)?;
        let refused = |cause| refusal(cause, &[&rule.key, &emission.fact.name]);
        // The cargo, credit, flight, distress and rescue components check source facts only:
        // no rule moves goods, credits nor vessels, declares a service nor calls for help.
        if Cargo::is_cargo_type(&emission.fact)
            || Credit::is_credit_type(&emission.fact)
            || Flight::is_flight_type(&emission.fact)
            || Supply::is_declaration(&emission.fact)
            || Distress::is_distress_type(&emission.fact)
            || Rescue::is_rescue_type(&emission.fact)
        {
            return Err(refused(AdmissionCause::UnhandledType));
        }
        if !definition.emitters.contains(&Emitter::WorldEngine) {
            return Err(refused(AdmissionCause::EmitterNotEngine));
        }
        if !definition
            .fields
            .keys()
            .all(|key| emission.fields.contains_key(key) || definition.optional.contains(key))
            || !emission
                .fields
                .keys()
                .all(|key| definition.fields.contains_key(key))
        {
            return Err(refused(AdmissionCause::FieldsMismatch));
        }
        // A source type brings variables: no rule may produce facts under its name.
        let brings = book
            .types
            .values()
            .any(|t| t.name == emission.fact.name && !t.variables.is_empty());
        if brings {
            return Err(refused(AdmissionCause::VariableFromRule));
        }
    }
    Ok(())
}

/// Each variable a rule reads or writes has one owner: one rule key, or one fact type name.
fn check_owners(book: &Rulebook) -> Result<(), AdmissionError> {
    let used: BTreeSet<&String> = book
        .rules
        .values()
        .flat_map(|rule| rule.reads.iter().chain(&rule.writes))
        .collect();
    for variable in used {
        let writers: BTreeSet<&str> = book
            .rules
            .values()
            .filter(|rule| rule.writes.contains(variable))
            .map(|rule| rule.key.as_str())
            .collect();
        let bringers: BTreeSet<&str> = book
            .types
            .values()
            .filter(|t| t.variables.contains_key(variable))
            .map(|t| t.name.as_str())
            .collect();
        if writers.len() + bringers.len() != 1 {
            let mut names = Vec::from([variable.as_str()]);
            names.extend(writers);
            names.extend(bringers);
            return Err(refusal(AdmissionCause::VariableOwner, &names));
        }
    }
    Ok(())
}

/// Each series reads a consumed type, over parameters, under names of its own
/// (specs/noyau/series-des-regles.md, section 3.7).
fn check_series(book: &Rulebook, rule: &RuleDefinition) -> Result<(), AdmissionError> {
    let Some(first) = rule.series.first() else {
        return Ok(());
    };
    // What an actor can know of the world is not modelled yet: no series for them.
    if matches!(
        rule.rule_type,
        RuleType::ActorDecision | RuleType::Information
    ) {
        return Err(refusal(
            AdmissionCause::SeriesForbidden,
            &[&first.name, &rule.key],
        ));
    }
    let mut taken: BTreeSet<String> = rule
        .reads
        .iter()
        .chain(rule.parameters.iter().map(|parameter| &parameter.name))
        .chain(rule.steps.iter().map(|step| &step.name))
        .cloned()
        .collect();
    for declaration in &rule.series {
        let refused = |cause| refusal(cause, &[&declaration.name, &rule.key]);
        if !rule.consumes.contains(&declaration.fact) {
            return Err(refused(AdmissionCause::SeriesNotConsumed));
        }
        let definition = cited(book, rule, &declaration.fact)?;
        let mut fields = declaration
            .keys
            .iter()
            .chain([&declaration.value])
            .chain(&declaration.weight);
        if declaration.keys.is_empty() || fields.any(|f| !definition.fields.contains_key(f)) {
            return Err(refused(AdmissionCause::FieldsMismatch));
        }
        if series::identity(rule, declaration).is_none() {
            return Err(refused(AdmissionCause::SeriesParameter));
        }
        for name in [
            declaration.amount_name(),
            declaration.quantity_name(),
            declaration.periods_name(),
        ] {
            if !taken.insert(name) {
                return Err(refused(AdmissionCause::DuplicateName));
            }
        }
    }
    Ok(())
}

/// Every read resolves, and tables are used as tables and only so.
fn check_reads(book: &Rulebook, rule: &RuleDefinition) -> Result<(), AdmissionError> {
    let mut tables = BTreeMap::new();
    for variable in &rule.reads {
        match book.reading(rule, variable) {
            Some(Reading::Table(keys)) => {
                tables.insert(variable.clone(), keys);
            }
            Some(Reading::Field(_)) => {}
            None => {
                return Err(refusal(
                    AdmissionCause::UnresolvableRead,
                    &[variable, &rule.key],
                ));
            }
        }
    }
    for declaration in &rule.series {
        let keys = declaration.keys.len();
        tables.insert(declaration.amount_name(), keys);
        tables.insert(declaration.quantity_name(), keys);
    }
    let in_steps = rule
        .steps
        .iter()
        .find_map(|step| misused(&step.expr, &tables));
    let in_emissions = rule.emissions.iter().find_map(|emission| {
        let condition = emission
            .condition
            .as_ref()
            .map(|condition| match condition {
                Condition::When(name) | Condition::Unless(name) => name,
            });
        emission
            .fields
            .values()
            .chain(condition)
            .map(String::as_str)
            .find(|name| tables.contains_key(*name))
    });
    match in_steps.or(in_emissions) {
        Some(name) => Err(refusal(
            AdmissionCause::IncompatibleNature,
            &[name, &rule.key],
        )),
        None => Ok(()),
    }
}

/// The first name used against its nature; `tables` gives the number of keys of each table.
fn misused<'a>(expr: &'a Expr, tables: &BTreeMap<String, usize>) -> Option<&'a str> {
    match expr {
        Expr::Name(name) => tables.contains_key(name.as_str()).then_some(name),
        Expr::Add(left, right)
        | Expr::Sub(left, right)
        | Expr::Mul(left, right)
        | Expr::FloorDiv(left, right)
        | Expr::Max(left, right) => misused(left, tables).or_else(|| misused(right, tables)),
        Expr::Lookup { table, keys } => {
            if tables.get(table.as_str()) != Some(&keys.len()) {
                return Some(table);
            }
            keys.iter().find_map(|key| misused(key, tables))
        }
    }
}

/// No chain of rules leads from a fact type back to itself.
fn check_cycles(book: &Rulebook) -> Result<(), AdmissionError> {
    let mut edges: BTreeSet<(&str, &str)> = book
        .rules
        .values()
        .flat_map(|rule| {
            rule.emissions
                .iter()
                .map(|emission| (rule.trigger.name.as_str(), emission.fact.name.as_str()))
        })
        .collect();
    // An edge that no edge leads to, or that leads to no edge, is on no cycle.
    loop {
        let sources: BTreeSet<&str> = edges.iter().map(|(from, _)| *from).collect();
        let targets: BTreeSet<&str> = edges.iter().map(|(_, to)| *to).collect();
        let before = edges.len();
        edges.retain(|(from, to)| targets.contains(from) && sources.contains(to));
        if edges.len() == before {
            break;
        }
    }
    if edges.is_empty() {
        return Ok(());
    }
    let names: BTreeSet<&str> = edges.iter().map(|(from, _)| *from).collect();
    let names: Vec<&str> = names.into_iter().collect();
    Err(refusal(AdmissionCause::TriggerCycle, &names))
}

fn notices(book: &Rulebook) -> Vec<AdmissionNotice> {
    let mut notices = Vec::new();
    for rule in book.rules.values() {
        for read in &rule.consumes {
            let newest = book
                .types
                .range((read.name.clone(), 0)..=(read.name.clone(), u32::MAX))
                .next_back()
                .map_or(read.version, |((_, version), _)| *version);
            let notice = AdmissionNotice::NewerTypeVersion {
                rule: rule.key.clone(),
                fact_type: read.name.clone(),
                read: read.version,
                newest,
            };
            if read.version < newest && !notices.contains(&notice) {
                notices.push(notice);
            }
        }
    }
    let names: BTreeSet<&String> = book.types.keys().map(|(name, _)| name).collect();
    for name in names {
        let read = book
            .rules
            .values()
            .any(|rule| rule.consumes.iter().any(|fact| fact.name == *name));
        if !read {
            notices.push(AdmissionNotice::TypeWithoutReader {
                fact_type: name.clone(),
            });
        }
    }
    notices
}
