use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use kernel::GroundKinematicProfile;
use serde::Deserialize;

#[derive(Clone, Debug)]
pub struct ActiveNavigationProfile {
    pub id: String,
    pub clearance_percent: i128,
    pub kinematics: GroundKinematicProfile,
}

#[derive(Debug, Deserialize)]
struct ProfilesFile {
    profiles: BTreeMap<String, ProfileDefinition>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileDefinition {
    ground_clearance_percent: i128,
    braking_distance_m: i128,
    final_distance_m: i128,
    final_entry_speed_m_s: String,
    held_thrust_tenths: i128,
}

pub fn load(path: &Path, id: &str) -> Result<ActiveNavigationProfile, String> {
    let bytes = fs::read(path).map_err(|_| "navigation_profiles.io".to_owned())?;
    let file: ProfilesFile =
        serde_json::from_slice(&bytes).map_err(|_| "navigation_profiles.malformed".to_owned())?;
    let definition = file
        .profiles
        .get(id)
        .ok_or_else(|| "navigation_profiles.unknown_profile".to_owned())?;
    if !(1..=100).contains(&definition.ground_clearance_percent)
        || definition.braking_distance_m < 0
        || definition.final_distance_m <= 0
        || (definition.braking_distance_m > 0
            && definition.braking_distance_m < definition.final_distance_m)
        || !(1..=10).contains(&definition.held_thrust_tenths)
    {
        return Err("navigation_profiles.invalid_parameters".to_owned());
    }
    let speed = definition
        .final_entry_speed_m_s
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite() && *value > 0.0)
        .ok_or_else(|| "navigation_profiles.invalid_speed".to_owned())?;
    let speed_um_s = (speed * 1_000_000.0).round() as i128;
    let profile = GroundKinematicProfile {
        braking_distance_nm: definition.braking_distance_m * 1_000_000_000,
        final_distance_nm: definition.final_distance_m * 1_000_000_000,
        final_entry_speed_um_s: speed_um_s,
        held_thrust_tenths: definition.held_thrust_tenths,
        ..GroundKinematicProfile::REFERENCE
    };
    if !profile.valid() {
        return Err("navigation_profiles.invalid_parameters".to_owned());
    }
    Ok(ActiveNavigationProfile {
        id: id.to_owned(),
        clearance_percent: definition.ground_clearance_percent,
        kinematics: profile,
    })
}
