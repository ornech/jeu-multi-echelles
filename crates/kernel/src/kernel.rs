//! Entry point of the kernel: records facts of the world; a robot reacts to
//! them by its protocol (`docs/decisions/2026-11-22-consignation-reactive-du-robot.md`).

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::catalog::{self, BOOTSTRAP_REASON, Catalog, DefinitionError};
use crate::creation::{self, CreationError};
use crate::entry::{self, EntryError};
#[cfg(feature = "test-support")]
use crate::fact::Producer;
use crate::fact::{EntityId, EntryContent, Fact, FactPayload, MessageParams};
use crate::fact_log::{FactLog, FactLogError};
use crate::intent::{self, Intent, IntentBody, IntentRejection};
#[cfg(feature = "test-support")]
use crate::ledger::LedgerRegistry;
use crate::market::MarketError;
#[cfg(feature = "test-support")]
use crate::market::{ComponentFact, Market};
use crate::protocol::ParamSource;
use crate::query::{self, LogbookView, PositionView, QueryRefusal};
use crate::rule::{
    AdmissionError, AdmissionNotice, EvalError, FactTypeDefinition, RuleDefinition, Rulebook, admit,
};
#[cfg(feature = "test-support")]
use crate::rule::{DeclaredFact, Emitter, TypeRef};
#[cfg(feature = "test-support")]
use alloc::collections::{BTreeMap, VecDeque};

/// Why a write produced no fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubmitError {
    /// This fact type is not emitted by the world engine (`x-emitters`).
    EmitterNotAllowed,
    /// The fact log refused the write (for example a tick going backwards).
    Log(FactLogError),
    /// A creation fact was refused by the validator.
    Creation(CreationError),
    /// A logbook entry was refused by the validator (MCD-19).
    Entry(EntryError),
    /// A definition fact of the catalogue was refused by the validator.
    Definition(DefinitionError),
    /// A batch of fact types and rules was refused: nothing of it is recorded.
    Admission(AdmissionError),
    /// The fact type, in this version, has no recorded definition.
    UndefinedFactType,
    /// The fields of the fact are not exactly those of its type definition.
    FieldsMismatch,
    /// The station market refused the fact.
    Market(MarketError),
}

/// A recorded source fact, and what failed on it, on the facts it led to, and on the
/// deadlines reached since the last report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Injection {
    pub fact_id: String,
    pub errors: Vec<EvalError>,
    pub refusals: Vec<MarketError>,
}

/// What failed while facts led to other facts: rules, and facts of rules the market refused.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reactions {
    pub errors: Vec<EvalError>,
    pub refusals: Vec<MarketError>,
}

/// Why a genesis was refused. `index` is the position of the fact in the
/// list given to [`Kernel::from_genesis`]; no text (A12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenesisError {
    /// The log already holds facts: a genesis only starts an empty log.
    LogNotEmpty,
    /// The fact is neither a definition fact nor a creation fact.
    NotAGenesisFact { index: usize },
    /// A creation reason is defined with a reason other than the bootstrap one.
    ReasonNotBootstrap { index: usize },
    /// The fact carries a creation reason that the catalogue does not admit
    /// for a genesis (or that it does not define).
    ReasonNotAdmitted { index: usize },
    /// A definition fact was refused by the validator.
    Definition {
        index: usize,
        cause: DefinitionError,
    },
    /// A creation fact was refused by the validator.
    Creation { index: usize, cause: CreationError },
}

/// Result of [`Kernel::intent_status`].
#[derive(Debug)]
pub enum IntentStatus<'a> {
    /// No fact of the log was produced by this identifier.
    Unknown,
    /// A fact was produced by this identifier, with the same content.
    Same(&'a Fact),
    /// A fact was produced by this identifier, with another content.
    Different(&'a Fact),
}

/// Fact log of one region, and the robots that react to its facts.
#[derive(Clone, Debug)]
pub struct Kernel {
    log: FactLog,
    /// Declared reasons (data); the market needs its own to open a line.
    #[cfg(feature = "test-support")]
    registry: LedgerRegistry,
    /// Failures not yet reported to a caller.
    #[cfg(feature = "test-support")]
    unreported: Reactions,
}

impl Kernel {
    pub fn new(region: &str) -> Self {
        Kernel {
            log: FactLog::new(region),
            #[cfg(feature = "test-support")]
            registry: LedgerRegistry::new(),
            #[cfg(feature = "test-support")]
            unreported: Reactions::default(),
        }
    }

    /// Production entry point for the first facts of a world: a new kernel
    /// whose log starts with `facts`, all at tick 0. Only definition and
    /// creation facts are admitted; a creation reason is defined only with the
    /// bootstrap reason; each fact goes through its usual validator. On the
    /// first refusal no kernel is returned (nothing is kept).
    pub fn from_genesis(region: &str, facts: Vec<FactPayload>) -> Result<Kernel, GenesisError> {
        let mut kernel = Kernel::new(region);
        kernel.apply_genesis(facts)?;
        Ok(kernel)
    }

    fn apply_genesis(&mut self, facts: Vec<FactPayload>) -> Result<(), GenesisError> {
        if self.log.iter().next().is_some() {
            return Err(GenesisError::LogNotEmpty);
        }
        for (index, payload) in facts.into_iter().enumerate() {
            if let FactPayload::WorldCreationReasonDefined { reason, .. } = &payload
                && reason != BOOTSTRAP_REASON
            {
                return Err(GenesisError::ReasonNotBootstrap { index });
            }
            if let Some(reason) = payload.creation_reason()
                && !catalog::Catalog::from_log(&self.log).reason_admitted_at_genesis(reason)
            {
                return Err(GenesisError::ReasonNotAdmitted { index });
            }
            if payload.is_definition() {
                self.record_definition(0, payload)
                    .map_err(|cause| GenesisError::Definition { index, cause })?;
            } else if payload.is_creation() {
                self.record_creation(0, payload)
                    .map_err(|cause| GenesisError::Creation { index, cause })?;
            } else {
                return Err(GenesisError::NotAGenesisFact { index });
            }
        }
        Ok(())
    }

    pub fn fact_log(&self) -> &FactLog {
        &self.log
    }

    /// Crate-private: only `from_genesis` and the test-support entry point
    /// write creation facts. Records a creation fact at `tick`, emitted by the world engine. The
    /// fact enters the log only if it carries all its mandatory links and
    /// they designate existing entities of the right kind (MCD-26).
    pub(crate) fn record_creation(
        &mut self,
        tick: u64,
        payload: FactPayload,
    ) -> Result<&Fact, CreationError> {
        creation::validate(&self.log, &payload)?;
        self.log
            .append(tick, None, payload)
            .map_err(CreationError::Log)
    }

    /// Records a definition fact of the catalogue at `tick`, emitted by the
    /// world engine. It enters the log only if it is new and what it cites is
    /// defined; the catalogue is then read back from the log.
    pub(crate) fn record_definition(
        &mut self,
        tick: u64,
        payload: FactPayload,
    ) -> Result<&Fact, DefinitionError> {
        catalog::validate(&self.log, &payload)?;
        self.log
            .append(tick, None, payload)
            .map_err(DefinitionError::Log)
    }

    /// Place where a character or a robot is, from the creation facts.
    pub fn location_of(&self, entity: EntityId) -> Option<EntityId> {
        creation::location_of(&self.log, entity)
    }

    /// Logbook whose original is placed in `vessel`, deduced from the
    /// creation facts.
    pub fn logbook_of_vessel(&self, vessel: EntityId) -> Option<EntityId> {
        creation::logbook_of_vessel(&self.log, vessel)
    }

    /// Records an entry written by a character or a robot. Test support only:
    /// the intention validator does not exist yet, so no production path.
    /// The entry enters the log only if it respects MCD-19; the log offers no
    /// way to modify or delete it afterwards (MCD-20).
    #[cfg(feature = "test-support")]
    pub fn record_entry(&mut self, tick: u64, payload: FactPayload) -> Result<&Fact, SubmitError> {
        self.reach(tick).map_err(SubmitError::Log)?;
        entry::validate(&self.log, &payload).map_err(SubmitError::Entry)?;
        let author = match &payload {
            FactPayload::LogbookEntryRecorded { author, .. } => Some(*author),
            _ => None,
        };
        self.log
            .append(tick, author, payload)
            .map_err(SubmitError::Log)
    }

    /// The character an account controls, from the assignment facts. Pure: writes nothing.
    pub fn controlled_character(&self, account: &str) -> Option<EntityId> {
        self.log.iter().find_map(|f| match f.payload() {
            FactPayload::CharacterControlAssigned {
                character,
                account: a,
                ..
            } if a == account => Some(*character),
            _ => None,
        })
    }

    /// Status of an intention identifier in the fact log
    /// (`specs/noyau/intention-statut.md`). Pure: nothing is written. The log is the only
    /// memory of intentions, so a caller that resubmits after a lost answer is recognised
    /// even across sessions and restarts. The tick is not compared.
    pub fn intent_status(&self, intent: &Intent) -> IntentStatus<'_> {
        let Some(fact) = self
            .log
            .iter()
            .find(|f| f.produced_by() == Some(intent.intent_id.as_str()))
        else {
            return IntentStatus::Unknown;
        };
        let IntentBody::LogbookEntryAdd {
            logbook,
            category,
            claim,
        } = &intent.body;
        let produced = FactPayload::LogbookEntryRecorded {
            logbook: *logbook,
            category: category.clone(),
            author: intent.character,
            content: EntryContent::Character {
                claim: claim.clone(),
            },
        };
        if fact.payload() == &produced {
            IntentStatus::Same(fact)
        } else {
            IntentStatus::Different(fact)
        }
    }

    /// Submits an authenticated intention at `tick`. Accepted, it produces a
    /// fact emitted by the intent validator, whose author is the character
    /// and whose `produced_by` is the intention; refused, it produces no
    /// fact and returns the reason.
    pub fn submit_intent(&mut self, tick: u64, intent: &Intent) -> Result<&Fact, IntentRejection> {
        let IntentBody::LogbookEntryAdd {
            logbook,
            category,
            claim,
        } = &intent.body;
        #[cfg(feature = "test-support")]
        self.reach(tick).map_err(IntentRejection::Log)?;
        intent::validate(&self.log, intent, *logbook, category, claim)?;
        let payload = FactPayload::LogbookEntryRecorded {
            logbook: *logbook,
            category: category.clone(),
            author: intent.character,
            content: EntryContent::Character {
                claim: claim.clone(),
            },
        };
        debug_assert!(payload.is_emitted_by_intent_validator());
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                payload,
            )
            .map_err(IntentRejection::Log)
    }

    /// Robot serving the logbook whose original is in `vessel`, deduced from
    /// the creation facts.
    pub fn serving_robot(&self, vessel: EntityId) -> Option<EntityId> {
        creation::serving_robot(&self.log, vessel)
    }

    /// Rights holder to whom `robot` is loyal, deduced (MCD-21).
    pub fn loyal_to(&self, robot: EntityId) -> Option<EntityId> {
        creation::loyal_to(&self.log, robot)
    }

    /// Berth of a vessel that has not left it yet, from the creation facts.
    pub fn moored_at(&self, vessel: EntityId) -> Option<EntityId> {
        creation::moored_at(&self.log, vessel)
    }

    /// Records a fact of the world at `tick`, as the world engine does (no
    /// actor, no intention), then lets the robot of the vessel react to it.
    /// Refused for a type whose `x-emitters` does not list the world engine.
    /// Test support only: not part of the production API.
    #[cfg(feature = "test-support")]
    pub fn record_world_fact(
        &mut self,
        tick: u64,
        payload: FactPayload,
    ) -> Result<&Fact, SubmitError> {
        self.reach(tick).map_err(SubmitError::Log)?;
        // Every world fact goes through the protocol of the robot, creation
        // facts included: `react` decides, by its exhaustive match.
        let id = if payload.is_definition() {
            self.record_definition(tick, payload)
                .map_err(SubmitError::Definition)?
                .id()
                .to_string()
        } else if payload.is_creation() {
            self.record_creation(tick, payload)
                .map_err(SubmitError::Creation)?
                .id()
                .to_string()
        } else {
            if !payload.is_emitted_by_world_engine() {
                return Err(SubmitError::EmitterNotAllowed);
            }
            self.log
                .append(tick, None, payload)
                .map_err(SubmitError::Log)?
                .id()
                .to_string()
        };
        self.react(&id)?;
        Ok(self
            .log
            .iter()
            .find(|f| f.id() == id)
            .expect("just recorded"))
    }

    /// Records the fact types and rule versions of one batch at `tick`, emitted by the world
    /// engine, once the whole batch is admitted together with the definitions already recorded:
    /// types first, then rules, all or none (specs/noyau/application-des-regles.md, 3.2).
    pub fn record_rules(
        &mut self,
        tick: u64,
        types: Vec<FactTypeDefinition>,
        rules: Vec<RuleDefinition>,
    ) -> Result<Vec<AdmissionNotice>, SubmitError> {
        // The deadlines reached run under the rules recorded before this batch.
        #[cfg(feature = "test-support")]
        self.reach(tick).map_err(SubmitError::Log)?;
        let book = Rulebook::from_facts(self.log.iter());
        let notices = admit(&book, &types, &rules).map_err(SubmitError::Admission)?;
        let types = types
            .into_iter()
            .map(|definition| FactPayload::FactTypeDefined(Box::new(definition)));
        let rules = rules
            .into_iter()
            .map(|rule| FactPayload::RuleDefined(Box::new(rule)));
        self.log
            .append_all(tick, None, None, types.chain(rules).collect())
            .map_err(SubmitError::Log)?;
        Ok(notices)
    }

    /// Gives the kernel the declared reasons (data). Test support only.
    #[cfg(feature = "test-support")]
    pub fn set_ledger_registry(&mut self, registry: LedgerRegistry) {
        self.registry = registry;
    }

    /// Advances the world to `tick`: processes each market deadline reached, in order, at its
    /// own tick (specs/noyau/marche-de-station.md, section 3.2). Test support only: no
    /// production actor declares a market line yet.
    #[cfg(feature = "test-support")]
    pub fn advance_to(&mut self, tick: u64) -> Result<Reactions, SubmitError> {
        self.reach(tick).map_err(SubmitError::Log)?;
        Ok(core::mem::take(&mut self.unreported))
    }

    /// Runs the deadlines reached at `tick`: called before any write at that tick.
    #[cfg(feature = "test-support")]
    fn reach(&mut self, tick: u64) -> Result<(), FactLogError> {
        let mut market = self.market();
        if market.next_due(tick).is_none() {
            return Ok(());
        }
        let mut book = Rulebook::from_facts(self.log.iter());
        while let Some(due) = market.next_due(tick) {
            let id = self.record_component(&mut market, due)?;
            self.apply_rules(&mut book, &mut market, &id)?;
        }
        Ok(())
    }

    #[cfg(feature = "test-support")]
    fn market(&self) -> Market {
        Market::from_facts(self.log.iter()).expect("only accepted facts are recorded")
    }

    #[cfg(feature = "test-support")]
    fn record_component(
        &mut self,
        market: &mut Market,
        component: ComponentFact,
    ) -> Result<String, FactLogError> {
        let cause = component.cause;
        let id = self
            .log
            .append_caused_by(
                component.tick,
                None,
                Some(cause.clone()),
                FactPayload::Declared(component.fact.clone()),
            )?
            .id()
            .to_string();
        market
            .record(&component.fact, Some(&cause), &id)
            .expect("the component records what the market accepts");
        Ok(id)
    }

    /// Records a source fact of a declared type at `tick`, written by `emitter`, then applies
    /// the rules to it and to the facts they produce, breadth first. Test support only: no
    /// production actor writes a source fact yet.
    #[cfg(feature = "test-support")]
    pub fn inject_source_fact(
        &mut self,
        tick: u64,
        emitter: Emitter,
        fact: TypeRef,
        fields: BTreeMap<String, i64>,
    ) -> Result<Injection, SubmitError> {
        self.reach(tick).map_err(SubmitError::Log)?;
        let mut book = Rulebook::from_facts(self.log.iter());
        let definition = book
            .definition(&fact)
            .ok_or(SubmitError::UndefinedFactType)?;
        if !definition.emitters.contains(&emitter) || Market::is_component_type(&fact) {
            return Err(SubmitError::EmitterNotAllowed);
        }
        if !fields.keys().eq(definition.fields.keys()) {
            return Err(SubmitError::FieldsMismatch);
        }
        let source = DeclaredFact { fact, fields };
        let mut market = self.market();
        market
            .check(&source, None, tick, &self.registry)
            .map_err(SubmitError::Market)?;
        let fact_id = self
            .log
            .append(tick, None, FactPayload::Declared(source.clone()))
            .map_err(SubmitError::Log)?
            .id()
            .to_string();
        market
            .record(&source, None, &fact_id)
            .map_err(SubmitError::Market)?;
        self.apply_rules(&mut book, &mut market, &fact_id)
            .map_err(SubmitError::Log)?;
        let Reactions { errors, refusals } = core::mem::take(&mut self.unreported);
        Ok(Injection {
            fact_id,
            errors,
            refusals,
        })
    }

    /// Applies the rules to a recorded fact, then to each fact recorded in turn, in recording
    /// order (specs/noyau/application-des-regles.md, 3.4 and 3.5); the market answers a demand
    /// with its flows in the same queue. `book` holds the facts recorded before the first one; a
    /// fact enters the book once its rules have read the tables.
    #[cfg(feature = "test-support")]
    fn apply_rules(
        &mut self,
        book: &mut Rulebook,
        market: &mut Market,
        first: &str,
    ) -> Result<(), FactLogError> {
        let mut pending = VecDeque::from([first.to_string()]);
        while let Some(id) = pending.pop_front() {
            let trigger = self
                .log
                .iter()
                .find(|f| f.id() == id)
                .expect("recorded")
                .clone();
            let productions = book.react(&trigger);
            book.record(&trigger);
            for production in productions {
                match production {
                    Ok(production) => {
                        let producer = Producer::Rule {
                            key: production.rule,
                            version: production.version,
                        };
                        // A fact the market refuses is not recorded; each accepted one counts
                        // for the next.
                        let mut trial = market.clone();
                        let mut accepted = Vec::new();
                        for fact in production.facts {
                            match trial
                                .check(&fact, Some(&id), trigger.tick(), &self.registry)
                                .and_then(|()| trial.record(&fact, Some(&id), ""))
                            {
                                Ok(()) => accepted.push(fact),
                                Err(refusal) => self.unreported.refusals.push(refusal),
                            }
                        }
                        let payloads = accepted
                            .iter()
                            .cloned()
                            .map(FactPayload::Declared)
                            .collect();
                        let recorded = self.log.append_all(
                            trigger.tick(),
                            Some(id.clone()),
                            Some(producer),
                            payloads,
                        )?;
                        for (fact, recorded_id) in accepted.iter().zip(&recorded) {
                            market
                                .record(fact, Some(&id), recorded_id)
                                .expect("accepted by the market");
                        }
                        pending.extend(recorded);
                    }
                    Err(error) => self.unreported.errors.push(error),
                }
            }
            if let Some(flows) = market.flows(&id, trigger.tick()) {
                pending.push_back(self.record_component(market, flows)?);
            }
        }
        Ok(())
    }

    /// The robot of the vessel concerned records the fact if its protocol says
    /// so: an entry with the robot as author and the fact as cause. No delay,
    /// no text: a message identifier with parameters.
    #[cfg_attr(not(feature = "test-support"), allow(dead_code))]
    fn react(&mut self, fact_id: &str) -> Result<(), SubmitError> {
        let fact = self
            .log
            .iter()
            .find(|f| f.id() == fact_id)
            .expect("recorded");
        let tick = fact.tick();
        // No wildcard arm: a new variant does not compile until it is decided
        // here whether it triggers a reaction.
        let (vessel, base) = match fact.payload() {
            FactPayload::VesselDepartureOccurred { vessel, base } => (*vessel, base.clone()),
            FactPayload::LogbookEntryRecorded { .. }
            | FactPayload::PlaceCreationCompleted { .. }
            | FactPayload::CharacterCreationCompleted { .. }
            | FactPayload::VesselRegistrationCompleted { .. }
            | FactPayload::LogbookCreationCompleted { .. }
            | FactPayload::RobotCreationCompleted { .. }
            | FactPayload::CharacterControlAssigned { .. }
            | FactPayload::EquipmentModelDefined { .. }
            | FactPayload::VesselTypeDefined { .. }
            | FactPayload::RobotModelDefined { .. }
            | FactPayload::AsteroidDefined { .. }
            | FactPayload::DrillModelDefined { .. }
            | FactPayload::MineModelDefined { .. }
            | FactPayload::PartsSourceDefined { .. }
            | FactPayload::RobotModelVersionDefined { .. }
            | FactPayload::LogbookEntryCategoryDefined { .. }
            | FactPayload::InterfaceTypeDefined { .. }
            | FactPayload::WorldCreationReasonDefined { .. }
            | FactPayload::RobotModelVersionInstalled { .. }
            | FactPayload::EntityCreated { .. }
            | FactPayload::EntityDestroyed { .. }
            | FactPayload::RegionIdBlockAssigned { .. }
            | FactPayload::RegionCheckpointed { .. }
            | FactPayload::RuleDefined(_)
            | FactPayload::FactTypeDefined(_)
            | FactPayload::Declared(_) => return Ok(()),
        };
        let fact_type = fact.fact_type();
        // The protocol is the one of the version installed on the robot,
        // read from the catalogue (itself read from the log).
        let (Some(robot), Some(logbook)) = (
            creation::serving_robot(&self.log, vessel),
            creation::logbook_of_vessel(&self.log, vessel),
        ) else {
            return Ok(());
        };
        let rule = creation::installed_version_of(&self.log, robot)
            .and_then(|v| Catalog::from_log(&self.log).version(&v).cloned())
            .and_then(|v| v.protocol.into_iter().find(|l| l.fact_type == fact_type));
        let Some(rule) = rule else {
            return Ok(());
        };
        let params: MessageParams = rule
            .params
            .iter()
            .map(|p| {
                let value = match p.source {
                    ParamSource::Base => base.clone(),
                    ParamSource::Tick => tick.to_string(),
                };
                (p.name.clone(), value)
            })
            .collect();
        let payload = FactPayload::LogbookEntryRecorded {
            logbook,
            category: rule.category,
            author: robot,
            content: EntryContent::Robot {
                message_id: rule.message_id,
                params,
            },
        };
        entry::validate(&self.log, &payload).map_err(SubmitError::Entry)?;
        self.log
            .append_caused_by(tick, Some(robot), Some(String::from(fact_id)), payload)
            .map_err(SubmitError::Log)?;
        Ok(())
    }

    /// Query: the logbook `reader` may read (the one he holds when `logbook` is `None`), as a
    /// view. Rights before place; nonexistent and foreign logbooks get the same refusal.
    pub fn read_logbook(
        &self,
        reader: EntityId,
        logbook: Option<EntityId>,
    ) -> Result<LogbookView, QueryRefusal> {
        query::read_logbook(&self.log, reader, logbook)
    }

    /// The logbook `character` holds the rights of, if any (the deduction the read uses).
    pub fn logbook_held_by(&self, character: EntityId) -> Option<EntityId> {
        query::logbook_held_by(&self.log, character)
    }

    /// Query: the place where `character` is.
    pub fn where_am_i(&self, character: EntityId) -> Result<PositionView, QueryRefusal> {
        query::where_am_i(&self.log, character)
    }

    /// Entries of `logbook`, in recording order. A query: it writes no fact.
    /// The logbook is a view of the fact log.
    pub fn logbook_entries(&self, logbook: EntityId) -> impl Iterator<Item = &Fact> {
        entry::entries_of(&self.log, logbook)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn reason_defined(id: &str, reason: &str) -> FactPayload {
        reason_with(id, reason, false)
    }

    fn reason_with(id: &str, reason: &str, genesis_admitted: bool) -> FactPayload {
        FactPayload::WorldCreationReasonDefined {
            creation_reason: id.to_string(),
            designation: id.to_string(),
            genesis_admitted,
            reason: reason.to_string(),
        }
    }

    fn character_with(reason: &str) -> FactPayload {
        FactPayload::CharacterCreationCompleted {
            character: EntityId(1),
            name: "Name".to_string(),
            place: EntityId(2),
            reason: reason.to_string(),
        }
    }

    #[test]
    fn genesis_accepts_a_bootstrap_reason() {
        let k = Kernel::from_genesis(
            "r1",
            vec![reason_defined(BOOTSTRAP_REASON, BOOTSTRAP_REASON)],
        )
        .unwrap();
        assert_eq!(k.fact_log().iter().count(), 1);
    }

    #[test]
    fn genesis_refuses_a_reason_other_than_bootstrap() {
        let r = Kernel::from_genesis("r1", vec![reason_defined("x", "x")]);
        assert_eq!(
            r.unwrap_err(),
            GenesisError::ReasonNotBootstrap { index: 0 }
        );
    }

    #[test]
    fn genesis_refuses_a_fact_that_is_neither_definition_nor_creation() {
        let fact = FactPayload::VesselDepartureOccurred {
            vessel: EntityId(1),
            base: String::from("b"),
        };
        let r = Kernel::from_genesis("r1", vec![fact]);
        assert_eq!(r.unwrap_err(), GenesisError::NotAGenesisFact { index: 0 });
    }

    #[test]
    fn genesis_refuses_a_non_empty_log() {
        let mut k = Kernel::new("r1");
        k.apply_genesis(vec![reason_defined(BOOTSTRAP_REASON, BOOTSTRAP_REASON)])
            .unwrap();
        let r = k.apply_genesis(vec![]);
        assert_eq!(r.unwrap_err(), GenesisError::LogNotEmpty);
    }

    #[test]
    fn genesis_goes_through_the_validators() {
        let r = Kernel::from_genesis(
            "r1",
            vec![
                reason_defined(BOOTSTRAP_REASON, BOOTSTRAP_REASON),
                reason_with("x", BOOTSTRAP_REASON, true),
                character_with("x"),
            ],
        );
        assert!(matches!(r, Err(GenesisError::Creation { index: 2, .. })));
    }

    #[test]
    fn genesis_refuses_a_reason_the_catalogue_does_not_admit() {
        let r = Kernel::from_genesis(
            "r1",
            vec![
                reason_defined(BOOTSTRAP_REASON, BOOTSTRAP_REASON),
                reason_with("fresh", BOOTSTRAP_REASON, false),
                character_with("fresh"),
            ],
        );
        assert_eq!(r.unwrap_err(), GenesisError::ReasonNotAdmitted { index: 2 });
    }

    #[test]
    fn genesis_refuses_the_bootstrap_reason_on_a_creation_fact() {
        let r = Kernel::from_genesis(
            "r1",
            vec![
                reason_defined(BOOTSTRAP_REASON, BOOTSTRAP_REASON),
                character_with(BOOTSTRAP_REASON),
            ],
        );
        assert_eq!(r.unwrap_err(), GenesisError::ReasonNotAdmitted { index: 1 });
    }

    #[test]
    fn genesis_refuses_an_undefined_reason() {
        let r = Kernel::from_genesis("r1", vec![character_with("nowhere")]);
        assert_eq!(r.unwrap_err(), GenesisError::ReasonNotAdmitted { index: 0 });
    }
}
