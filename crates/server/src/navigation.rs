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
    let speed_um_s = parse_speed_um_s(&definition.final_entry_speed_m_s)
        .ok_or_else(|| "navigation_profiles.invalid_speed".to_owned())?;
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

// Decimal input is converted directly to integer micrometres per second,
// rounding half upwards without a binary floating-point intermediate.
fn parse_speed_um_s(text: &str) -> Option<i128> {
    let text = text.strip_prefix('+').unwrap_or(text);
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((m, e)) => (m, e.parse::<i32>().ok()?),
        None => (text, 0),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = format!("{whole}{fraction}");
    if digits.is_empty() || !digits.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let value = digits.parse::<i128>().ok()?;
    let power = exponent
        .checked_add(6)?
        .checked_sub(i32::try_from(fraction.len()).ok()?)?;
    let scaled = if power >= 0 {
        value.checked_mul(10_i128.checked_pow(u32::try_from(power).ok()?)?)?
    } else {
        let divisor = 10_i128.checked_pow(power.unsigned_abs())?;
        let quotient = value / divisor;
        quotient.checked_add(i128::from(value % divisor >= divisor / 2))?
    };
    (scaled > 0).then_some(scaled)
}

#[cfg(test)]
mod tests {
    use super::parse_speed_um_s;

    #[test]
    fn speed_input_is_rounded_in_integer_units() {
        assert_eq!(parse_speed_um_s("3.8"), Some(3_800_000));
        assert_eq!(parse_speed_um_s("+38e-1"), Some(3_800_000));
        assert_eq!(parse_speed_um_s(".0000005"), Some(1));
        assert_eq!(parse_speed_um_s("3.8000004"), Some(3_800_000));
        assert_eq!(parse_speed_um_s("3.8000005"), Some(3_800_001));
        for invalid in ["-1", "0", "NaN", "inf", "1e9999", "1.2.3", ""] {
            assert_eq!(parse_speed_um_s(invalid), None, "{invalid}");
        }
    }
}
