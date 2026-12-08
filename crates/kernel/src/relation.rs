//! Directed organization relations and their dated manifestations.
//! The component stores facts and applies only the deterministic level change
//! defined by a manifestation; it never creates an open conflict.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Serialize, Serializer};

use crate::fact::{EntityId, Fact, FactPayload};
use crate::rule::{DeclaredFact, TypeRef};
use crate::snapshot::{ApplyError, RegionState};

const ATTITUDE_DECLARED: &str = "relation.attitude.declared";
const MANIFESTED: &str = "relation.manifested";
const VERSION: u32 = 1;
const ALLIANCE: i64 = 0;
const HOSTILITY: i64 = 5;
const OPEN_CONFLICT: i64 = 6;

/// Why a relation fact was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationError {
    MissingField,
    SameOrganization,
    BadLevel,
    Duplicate,
    UnknownRelation,
    BadKind,
    BadPlace,
    BadIntensity,
}

impl RelationError {
    pub fn code(self) -> &'static str {
        match self {
            Self::MissingField => "relation_missing_field",
            Self::SameOrganization => "relation_same_organization",
            Self::BadLevel => "relation_bad_level",
            Self::Duplicate => "relation_duplicate",
            Self::UnknownRelation => "relation_unknown",
            Self::BadKind => "relation_bad_kind",
            Self::BadPlace => "relation_bad_place",
            Self::BadIntensity => "relation_bad_intensity",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RelationView {
    pub source: EntityId,
    pub target: EntityId,
    pub level: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RelationManifestationView {
    pub source: EntityId,
    pub target: EntityId,
    pub kind: String,
    pub place: EntityId,
    pub intensity: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Relations {
    #[serde(serialize_with = "serialize_attitudes")]
    attitudes: BTreeMap<(EntityId, EntityId), i64>,
    manifestations: Vec<RelationManifestationView>,
}

fn serialize_attitudes<S: Serializer>(
    attitudes: &BTreeMap<(EntityId, EntityId), i64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(attitudes)
}

fn field(fact: &DeclaredFact, name: &str) -> Result<i64, RelationError> {
    fact.fields
        .get(name)
        .copied()
        .ok_or(RelationError::MissingField)
}

fn pair(fact: &DeclaredFact) -> Result<(EntityId, EntityId), RelationError> {
    let source = field(fact, "source")?;
    let target = field(fact, "target")?;
    if source <= 0 || target <= 0 {
        return Err(RelationError::BadLevel);
    }
    let source = EntityId(u64::try_from(source).map_err(|_| RelationError::BadLevel)?);
    let target = EntityId(u64::try_from(target).map_err(|_| RelationError::BadLevel)?);
    if source == target {
        return Err(RelationError::SameOrganization);
    }
    Ok((source, target))
}

fn kind(fact: &DeclaredFact) -> Result<String, RelationError> {
    let kind = fact
        .fields
        .get("kind")
        .copied()
        .ok_or(RelationError::MissingField)?;
    Ok(match kind {
        0 => "cooperation",
        1 => "competition",
        2 => "negotiation",
        3 => "restriction",
        4 => "escalation",
        5 => "deescalation",
        _ => return Err(RelationError::BadKind),
    }
    .to_string())
}

impl Relations {
    pub fn fact_types() -> [TypeRef; 2] {
        [ATTITUDE_DECLARED, MANIFESTED].map(|name| TypeRef {
            name: name.to_string(),
            version: VERSION,
        })
    }

    pub fn attitude(&self, source: EntityId, target: EntityId) -> Option<i64> {
        self.attitudes.get(&(source, target)).copied()
    }

    pub fn attitudes(&self) -> impl Iterator<Item = RelationView> + '_ {
        self.attitudes
            .iter()
            .map(|(&(source, target), &level)| RelationView {
                source,
                target,
                level,
            })
    }

    pub fn manifestations(&self) -> impl Iterator<Item = &RelationManifestationView> {
        self.manifestations.iter()
    }

    pub fn check(&self, fact: &DeclaredFact) -> Result<(), RelationError> {
        if fact.fact.version != VERSION {
            return Ok(());
        }
        match fact.fact.name.as_str() {
            ATTITUDE_DECLARED => {
                let pair = pair(fact)?;
                let level = field(fact, "level")?;
                if !(ALLIANCE..=OPEN_CONFLICT).contains(&level) {
                    return Err(RelationError::BadLevel);
                }
                if self.attitudes.contains_key(&pair) {
                    return Err(RelationError::Duplicate);
                }
                Ok(())
            }
            MANIFESTED => {
                let pair = pair(fact)?;
                if !self.attitudes.contains_key(&pair) {
                    return Err(RelationError::UnknownRelation);
                }
                let place = field(fact, "place")?;
                if place <= 0 {
                    return Err(RelationError::BadPlace);
                }
                let intensity = field(fact, "intensity")?;
                if !(1..=1_000).contains(&intensity) {
                    return Err(RelationError::BadIntensity);
                }
                kind(fact).map(|_| ())
            }
            _ => Ok(()),
        }
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        let FactPayload::Declared(declared) = fact.payload() else {
            return;
        };
        if declared.fact.version != VERSION {
            return;
        }
        match declared.fact.name.as_str() {
            ATTITUDE_DECLARED => {
                let Ok(pair) = pair(declared) else { return };
                let Ok(level) = field(declared, "level") else {
                    return;
                };
                self.attitudes.insert(pair, level);
            }
            MANIFESTED => {
                let Ok(pair) = pair(declared) else { return };
                let Ok(kind) = kind(declared) else { return };
                let Ok(place) = field(declared, "place") else {
                    return;
                };
                let Ok(intensity) = field(declared, "intensity") else {
                    return;
                };
                let place = EntityId(u64::try_from(place).unwrap_or_default());
                self.manifestations.push(RelationManifestationView {
                    source: pair.0,
                    target: pair.1,
                    kind: kind.clone(),
                    place,
                    intensity,
                });
                let Some(level) = self.attitudes.get_mut(&pair) else {
                    return;
                };
                let delta = match kind.as_str() {
                    "cooperation" | "negotiation" | "deescalation" => -intensity,
                    "competition" | "restriction" => intensity,
                    "escalation" => intensity.saturating_mul(2),
                    _ => 0,
                };
                *level = level.saturating_add(delta).clamp(ALLIANCE, HOSTILITY);
            }
            _ => {}
        }
    }
}

impl RegionState for Relations {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        self.follow(fact);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn attitude(source: u64, target: u64, level: i64) -> Fact {
        Fact::of_zero_state(FactPayload::Declared(DeclaredFact {
            fact: TypeRef {
                name: ATTITUDE_DECLARED.to_string(),
                version: VERSION,
            },
            fields: [
                ("source".to_string(), source as i64),
                ("target".to_string(), target as i64),
                ("level".to_string(), level),
            ]
            .into_iter()
            .collect(),
        }))
    }

    fn manifestation(kind: i64, place: u64) -> Fact {
        Fact::of_zero_state(FactPayload::Declared(DeclaredFact {
            fact: TypeRef {
                name: MANIFESTED.to_string(),
                version: VERSION,
            },
            fields: [
                ("source".to_string(), 1),
                ("target".to_string(), 2),
                ("kind".to_string(), kind),
                ("place".to_string(), place as i64),
                ("intensity".to_string(), 1),
            ]
            .into_iter()
            .collect(),
        }))
    }

    #[test]
    // RO-T03, RO-T04, RO-T05
    fn six_manifestations_are_admitted_and_change_the_relation() {
        let mut relations = Relations::default();
        relations.apply(&attitude(1, 2, 3)).unwrap();
        for kind in 0..=5 {
            let fact = manifestation(kind, 10);
            let FactPayload::Declared(declared) = fact.payload() else {
                unreachable!()
            };
            assert!(relations.check(declared).is_ok());
            relations.apply(&fact).unwrap();
        }
        assert_eq!(relations.manifestations().count(), 6);
        assert_eq!(relations.attitude(EntityId(1), EntityId(2)), Some(4));
    }

    #[test]
    // RO-T04, RO-T07
    fn escalation_never_creates_open_conflict() {
        let mut relations = Relations::default();
        relations.apply(&attitude(1, 2, HOSTILITY)).unwrap();
        relations.apply(&manifestation(4, 10)).unwrap();
        assert_eq!(
            relations.attitude(EntityId(1), EntityId(2)),
            Some(HOSTILITY)
        );
    }

    #[test]
    // RO-T02
    fn directions_coexist_without_becoming_symmetric() {
        let mut relations = Relations::default();
        relations.apply(&attitude(1, 2, 4)).unwrap();
        relations.apply(&attitude(2, 1, 2)).unwrap();
        assert_eq!(relations.attitude(EntityId(1), EntityId(2)), Some(4));
        assert_eq!(relations.attitude(EntityId(2), EntityId(1)), Some(2));
    }
}
