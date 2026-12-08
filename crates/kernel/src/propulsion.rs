//! Deterministic propulsion setpoints and effective thrust.
//!
//! A command is a general setpoint for one engine or a declared engine group.
//! Effective thrust is produced by each engine, not supplied by the caller.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;

pub const SETPOINT_MAX: i64 = 10_000;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineState {
    pub target: i64,
    pub effective: i64,
    pub maximum: i64,
    pub ramp_per_tick: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PropulsionError {
    UnknownTarget,
    UnknownSetpoint,
    SetpointOutOfRange,
    EmptyGroup,
    UnknownGroupMember,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Propulsion {
    engines: BTreeMap<String, EngineState>,
    groups: BTreeMap<String, Vec<String>>,
    accepted: BTreeMap<String, Vec<i64>>,
    levels: BTreeMap<String, BTreeMap<String, i64>>,
    targets: BTreeMap<String, i64>,
}

impl Propulsion {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_engine(&mut self, id: impl Into<String>, maximum: i64, ramp_per_tick: i64) {
        let id = id.into();
        self.engines.insert(
            id.clone(),
            EngineState {
                target: 0,
                effective: 0,
                maximum,
                ramp_per_tick: ramp_per_tick.max(1),
            },
        );
        self.accepted.entry(id).or_default();
    }

    pub fn accept_setpoint(&mut self, target: &str, setpoint: i64) -> Result<(), PropulsionError> {
        if !(0..=SETPOINT_MAX).contains(&setpoint) {
            return Err(PropulsionError::SetpointOutOfRange);
        }
        if !self.engines.contains_key(target) && !self.groups.contains_key(target) {
            return Err(PropulsionError::UnknownTarget);
        }
        self.accepted
            .entry(String::from(target))
            .or_default()
            .push(setpoint);
        Ok(())
    }

    pub fn accept_level(
        &mut self,
        target: &str,
        key: impl Into<String>,
        setpoint: i64,
    ) -> Result<(), PropulsionError> {
        if !(0..=SETPOINT_MAX).contains(&setpoint) {
            return Err(PropulsionError::SetpointOutOfRange);
        }
        if !self.engines.contains_key(target) && !self.groups.contains_key(target) {
            return Err(PropulsionError::UnknownTarget);
        }
        self.accepted
            .entry(String::from(target))
            .or_default()
            .push(setpoint);
        self.levels
            .entry(String::from(target))
            .or_default()
            .insert(key.into(), setpoint);
        Ok(())
    }

    pub fn command_level(&mut self, target: &str, key: &str) -> Result<(), PropulsionError> {
        let setpoint = self
            .levels
            .get(target)
            .and_then(|levels| levels.get(key))
            .copied()
            .ok_or(PropulsionError::UnknownSetpoint)?;
        self.command(target, setpoint)
    }

    pub fn add_group(
        &mut self,
        id: impl Into<String>,
        members: Vec<String>,
    ) -> Result<(), PropulsionError> {
        if members.is_empty() {
            return Err(PropulsionError::EmptyGroup);
        }
        if members
            .iter()
            .any(|member| !self.engines.contains_key(member))
        {
            return Err(PropulsionError::UnknownGroupMember);
        }
        self.groups.insert(id.into(), members);
        Ok(())
    }

    pub fn command(&mut self, target: &str, setpoint: i64) -> Result<(), PropulsionError> {
        let members = self.members(target)?;
        let accepted = self
            .accepted
            .get(target)
            .is_some_and(|values| values.contains(&setpoint));
        if !accepted {
            return Err(PropulsionError::UnknownSetpoint);
        }
        self.targets.insert(String::from(target), setpoint);
        for member in members {
            self.engines
                .get_mut(&member)
                .expect("validated group member")
                .target = setpoint;
        }
        Ok(())
    }

    pub fn advance(&mut self) {
        for engine in self.engines.values_mut() {
            let desired = engine.target.min(engine.maximum);
            let delta = desired - engine.effective;
            if delta.abs() <= engine.ramp_per_tick {
                engine.effective = desired;
            } else {
                engine.effective += delta.signum() * engine.ramp_per_tick;
            }
        }
    }

    pub fn target(&self, target: &str) -> Option<i64> {
        self.targets.get(target).copied()
    }

    pub fn engine(&self, id: &str) -> Option<&EngineState> {
        self.engines.get(id)
    }

    pub fn group_members(&self, id: &str) -> Option<&[String]> {
        self.groups.get(id).map(Vec::as_slice)
    }

    pub fn effective(&self, target: &str) -> Option<i64> {
        let members = self.members(target).ok()?;
        Some(
            members
                .iter()
                .filter_map(|member| self.engines.get(member))
                .map(|engine| engine.effective)
                .sum(),
        )
    }

    fn members(&self, target: &str) -> Result<Vec<String>, PropulsionError> {
        if self.engines.contains_key(target) {
            return Ok(vec![String::from(target)]);
        }
        self.groups
            .get(target)
            .cloned()
            .ok_or(PropulsionError::UnknownTarget)
    }
}

#[cfg(test)]
mod tests {
    use super::{Propulsion, SETPOINT_MAX};

    #[test]
    fn named_level_resolves_to_normalized_setpoint() {
        let mut propulsion = Propulsion::new();
        propulsion.add_engine("port", SETPOINT_MAX, SETPOINT_MAX);
        propulsion
            .accept_level("port", "cruise", 3_000)
            .expect("level");
        propulsion.command_level("port", "cruise").expect("command");
        assert_eq!(propulsion.target("port"), Some(3_000));
    }

    #[test]
    fn group_has_its_own_named_level() {
        let mut propulsion = Propulsion::new();
        propulsion.add_engine("port", SETPOINT_MAX, SETPOINT_MAX);
        propulsion.add_engine("starboard", SETPOINT_MAX, SETPOINT_MAX);
        propulsion
            .add_group("main", alloc::vec!["port".into(), "starboard".into()])
            .expect("group");
        propulsion
            .accept_level("main", "cruise", 3_000)
            .expect("level");
        propulsion.command_level("main", "cruise").expect("command");
        assert_eq!(propulsion.target("main"), Some(3_000));
        assert_eq!(propulsion.engine("port").expect("engine").target, 3_000);
        assert_eq!(
            propulsion.engine("starboard").expect("engine").target,
            3_000
        );
    }
}
