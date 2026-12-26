//! A player joining a world already under way
//! (`specs/noyau/serveur-sur-le-monde-de-depart.md`, section 8): what the zero state would have
//! given it enters the world as new entities, next to those already there.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::Kernel;
use crate::creation::EntityKind;
use crate::fact::{EntityId, FactPayload, Owner};
use crate::fact_log::FactLogError;
use crate::flight::{Flight, delivery_dock};
use crate::personal_items::{ItemId, ItemLocation};
use crate::rng::{self, Context, ContextKind, DrawKey, DrawType};
use crate::zero_state::{self, ZeroObjectError};

/// First identifier of the entities an arrival creates, between those of the vessels sold and
/// the largest a double holds, and room left to each arrival.
const NAMESPACE: u64 = (1 << 52) + (1 << 51);
const ENTITIES_PER_ARRIVAL: u64 = 4096;

/// Why a player did not enter the world: nothing is recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArrivalError {
    /// The account already controls a character.
    AlreadyThere,
    /// The world described gives no vessel to the account.
    NoVessel,
    Object(ZeroObjectError),
    Log(FactLogError),
}

/// What a zero state gives an account.
struct Belongings<'a> {
    character: EntityId,
    vessel: EntityId,
    /// The station its vessel is at.
    port: EntityId,
    /// The objects that describe its vessel, those aboard and what they own.
    objects: Vec<&'a FactPayload>,
    /// The entities and the items these objects create.
    created: BTreeSet<u64>,
}

/// The entities and items `object` creates.
fn created_by(object: &FactPayload) -> Vec<u64> {
    match object {
        FactPayload::PlaceCreationCompleted { place, .. } => alloc::vec![place.0],
        FactPayload::CharacterCreationCompleted { character, .. } => alloc::vec![character.0],
        FactPayload::LogbookCreationCompleted { logbook, .. } => alloc::vec![logbook.0],
        FactPayload::PersonalItemInstanceDeclared { item, .. } => alloc::vec![item.0],
        FactPayload::VesselRegistrationCompleted {
            vessel,
            systems,
            modules,
            ..
        } => {
            let mut ids = alloc::vec![vessel.0];
            for system in systems {
                ids.push(system.system.0);
                ids.extend(system.components.iter().map(|c| c.component.0));
            }
            ids.extend(modules.iter().map(|m| m.installed_module.0));
            ids
        }
        _ => Vec::new(),
    }
}

/// The field of a declared object that names the vessel or the character it describes.
fn described_field(name: &str) -> &'static str {
    if name.starts_with("vessel.") {
        "vessel_id"
    } else {
        "owner"
    }
}

/// The entity `object` describes, when it is of a kind an arrival takes along.
fn described_by(object: &FactPayload) -> Option<EntityId> {
    match object {
        FactPayload::PlaceCreationCompleted { place, .. }
        | FactPayload::PlaceAuthorityDeclared { place, .. } => Some(*place),
        FactPayload::CharacterCreationCompleted { character, .. }
        | FactPayload::CharacterControlAssigned { character, .. }
        | FactPayload::VesselCrewMemberAssigned { character, .. }
        | FactPayload::CharacterInitialAffiliationAssigned { character, .. } => Some(*character),
        FactPayload::VesselRegistrationCompleted { vessel, .. } => Some(*vessel),
        FactPayload::LogbookCreationCompleted { rights_holder, .. } => Some(*rights_holder),
        FactPayload::PersonalItemInstanceDeclared { owner, .. } => Some(*owner),
        // Where it waits is decided on arrival.
        FactPayload::Declared(_) if Flight::holding_of(object).is_some() => None,
        FactPayload::Declared(fact) => fact
            .fields
            .get(described_field(&fact.fact.name))
            .and_then(|id| u64::try_from(*id).ok())
            .map(EntityId),
        _ => None,
    }
}

impl<'a> Belongings<'a> {
    fn of(world: &'a [FactPayload], account: &str) -> Option<Self> {
        let character = world.iter().find_map(|object| match object {
            FactPayload::CharacterControlAssigned {
                character,
                account: holder,
                ..
            } if holder == account => Some(*character),
            _ => None,
        })?;
        let vessel = world.iter().find_map(|object| match object {
            FactPayload::VesselCrewMemberAssigned {
                vessel,
                character: member,
                ..
            } if *member == character => Some(*vessel),
            _ => None,
        })?;
        let (port, place) = world.iter().find_map(|object| match object {
            FactPayload::VesselRegistrationCompleted {
                vessel: registered,
                moored_at,
                place,
                ..
            } if *registered == vessel => Some((*moored_at, *place)),
            _ => None,
        })?;
        let mut described = BTreeSet::from([vessel, place]);
        for object in world {
            if let FactPayload::VesselCrewMemberAssigned {
                vessel: served,
                character,
                ..
            } = object
                && *served == vessel
            {
                described.insert(*character);
            }
        }
        let objects: Vec<&FactPayload> = world
            .iter()
            .filter(|object| described_by(object).is_some_and(|id| described.contains(&id)))
            .collect();
        let created = objects
            .iter()
            .flat_map(|object| created_by(object))
            .collect();
        Some(Self {
            character,
            vessel,
            port,
            objects,
            created,
        })
    }
}

/// The identifiers of the entities created, and what does not depend on them.
struct Renumbering(BTreeMap<u64, u64>);

impl Renumbering {
    fn number(&self, id: &mut u64) {
        if let Some(new) = self.0.get(id) {
            *id = *new;
        }
    }

    fn entity(&self, id: &mut EntityId) {
        self.number(&mut id.0);
    }

    fn apply(&self, object: &mut FactPayload) {
        match object {
            FactPayload::PlaceCreationCompleted { place, .. }
            | FactPayload::PlaceAuthorityDeclared { place, .. } => self.entity(place),
            FactPayload::CharacterCreationCompleted {
                character, place, ..
            } => {
                self.entity(character);
                self.entity(place);
            }
            FactPayload::CharacterControlAssigned { character, .. }
            | FactPayload::CharacterInitialAffiliationAssigned { character, .. } => {
                self.entity(character);
            }
            FactPayload::VesselCrewMemberAssigned {
                vessel, character, ..
            } => {
                self.entity(vessel);
                self.entity(character);
            }
            FactPayload::VesselRegistrationCompleted {
                vessel,
                owner,
                place,
                systems,
                modules,
                ..
            } => {
                self.entity(vessel);
                self.entity(place);
                if let Owner::Character(owner) = owner {
                    self.entity(owner);
                }
                for system in systems {
                    self.entity(&mut system.system);
                    for component in &mut system.components {
                        self.entity(&mut component.component);
                    }
                }
                for module in modules {
                    self.entity(&mut module.installed_module);
                }
            }
            FactPayload::LogbookCreationCompleted {
                logbook,
                rights_holder,
                original_vessel,
                ..
            } => {
                self.entity(logbook);
                self.entity(rights_holder);
                self.entity(original_vessel);
            }
            FactPayload::PersonalItemInstanceDeclared {
                item: ItemId(item),
                owner,
                location,
                ..
            } => {
                self.number(item);
                self.entity(owner);
                match location {
                    ItemLocation::Carried(holder) | ItemLocation::Locker(holder) => {
                        self.entity(holder);
                    }
                    ItemLocation::Floor { vessel, .. } => self.entity(vessel),
                    ItemLocation::StationFloor { .. } => {}
                }
            }
            FactPayload::Declared(fact) => {
                let field = described_field(&fact.fact.name);
                if let Some(value) = fact.fields.get_mut(field)
                    && let Ok(mut id) = u64::try_from(*value)
                {
                    self.number(&mut id);
                    *value = i64::try_from(id).unwrap_or(*value);
                }
            }
            _ => {}
        }
    }
}

impl Kernel {
    /// Lets the player of `account` enter the world at `tick`, with what `world`, the objects of
    /// a zero state that has a seat for it, gives it there: a vessel, its crew, a character, its
    /// account and its belongings. They are new entities, so nobody loses anything. The vessel
    /// takes a free dock of its port, or waits near it, as at the zero state. All or nothing is
    /// recorded.
    pub fn welcome(
        &mut self,
        tick: u64,
        account: &str,
        world: &[FactPayload],
    ) -> Result<EntityId, ArrivalError> {
        if self.controlled_character(account).is_some() {
            return Err(ArrivalError::AlreadyThere);
        }
        let given = Belongings::of(world, account).ok_or(ArrivalError::NoVessel)?;
        let renumbering = Renumbering(
            given
                .created
                .iter()
                .copied()
                .zip(self.first_free_arrival()..)
                .collect(),
        );
        let mut character = given.character;
        let mut vessel = given.vessel;
        renumbering.entity(&mut character);
        renumbering.entity(&mut vessel);
        let mut holding = None;
        let mut facts = Vec::new();
        for object in &given.objects {
            let mut object = (*object).clone();
            renumbering.apply(&mut object);
            match &mut object {
                FactPayload::CharacterCreationCompleted {
                    character, name, ..
                } => {
                    if let Some(drawn) = self.arrival_name(*character, given.port, tick) {
                        *name = drawn;
                    }
                }
                FactPayload::VesselRegistrationCompleted {
                    vessel_class,
                    moored_at,
                    dock,
                    permanent_identity,
                    name,
                    ..
                } => {
                    *name = self.next_registration(name);
                    permanent_identity.clone_from(name);
                    *dock = self.arrival_dock(vessel_class, *moored_at);
                    if dock.is_none() {
                        holding = Some(self.arrival_holding(vessel, *moored_at, vessel_class));
                    }
                }
                _ => {}
            }
            facts.push(object);
        }
        facts.extend(holding);
        let holding = zero_state::holding_vessels(&facts);
        let mut state = self.log.state().clone();
        for fact in &facts {
            zero_state::check(&mut state, fact, &holding).map_err(ArrivalError::Object)?;
            state.absorb(fact.clone());
        }
        self.log
            .append_all(tick, None, None, None, facts)
            .map_err(ArrivalError::Log)?;
        Ok(character)
    }

    /// The first identifier of the next arrival.
    fn first_free_arrival(&self) -> u64 {
        self.entities()
            .known()
            .range(EntityId(NAMESPACE)..EntityId(1 << 53))
            .next_back()
            .map_or(NAMESPACE, |(last, _)| {
                NAMESPACE + ((last.0 - NAMESPACE) / ENTITIES_PER_ARRIVAL + 1) * ENTITIES_PER_ARRIVAL
            })
    }

    /// The first registration no vessel carries, in the series of `registration`.
    fn next_registration(&self, registration: &str) -> String {
        let series = registration
            .rsplit_once('-')
            .map_or(registration, |(series, _)| series);
        let taken: BTreeSet<&str> = self
            .entities()
            .known()
            .iter()
            .filter(|(_, kind)| **kind == EntityKind::Vessel)
            .filter_map(|(id, _)| self.entities().name_of(*id))
            .collect();
        (1_u64..)
            .map(|rank| format!("{series}-{rank:02}"))
            .find(|name| !taken.contains(name.as_str()))
            .unwrap_or_default()
    }

    /// The name of someone who arrives, drawn from the names of the population.
    fn arrival_name(&self, character: EntityId, port: EntityId, tick: u64) -> Option<String> {
        let key = DrawKey {
            seed: self.log.seed(),
            entity: character,
            context: Context::new(ContextKind::Region, port.0 & ((1 << 56) - 1)).ok()?,
            local_tick: tick,
            draw_type: DrawType::Quest,
        };
        self.quests().name_of_seed(rng::draw(&key, 0).ok()?)
    }

    fn arrival_dock(&self, class: &str, station: EntityId) -> Option<u32> {
        let state = self.log.state();
        let class = state.catalog.vessel_class(class)?;
        if !class.dockable {
            return None;
        }
        delivery_dock(class.plan.hull, station, None, &state.around_flight())
    }

    fn arrival_holding(&self, vessel: EntityId, station: EntityId, class: &str) -> FactPayload {
        let code = |id: EntityId| i64::try_from(id.0).unwrap_or(i64::MAX);
        let dockable = self
            .catalog()
            .vessel_class(class)
            .is_some_and(|class| class.dockable);
        Flight::holding(code(vessel), code(station), dockable)
    }
}
