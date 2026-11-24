//! PROVISIONAL(g1-storage): the facts a region produces, as canonical bytes with their hash, the
//! per-region quota cut at the end of a tick and a digest of a region (plan section 4, BS-I7) ;
//! exit: accepted decision on the durable FactLog schema.
use crate::verify::{FactKey, Written, sha256};
use std::fmt;
use toy_world::Params;

#[derive(Debug)]
pub enum FactsError {
    /// Regions are numbered from 1 to the profile's region count.
    UnknownRegion { region: u64, regions: u64 },
    /// The toy world or the canonical form refused (message of the underlying error).
    Source(String),
}

impl fmt::Display for FactsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FactsError::UnknownRegion { region, regions } => {
                write!(f, "region {region} is outside 1..={regions}")
            }
            FactsError::Source(message) => f.write_str(message),
        }
    }
}

/// Runs one region of the toy world and returns its facts in recording order.
pub fn region_facts(params: &Params, region: u64) -> Result<Vec<Written>, FactsError> {
    if region == 0 || region > params.regions {
        return Err(FactsError::UnknownRegion {
            region,
            regions: params.regions,
        });
    }
    let run =
        toy_world::run_region(params, region).map_err(|e| FactsError::Source(format!("{e:?}")))?;
    run.log()
        .iter()
        .map(|fact| {
            let bytes = fact
                .canonical_bytes()
                .map_err(|e| FactsError::Source(format!("{e:?}")))?;
            let hash = fact
                .hash()
                .map_err(|e| FactsError::Source(format!("{e:?}")))?
                .0;
            Ok(Written {
                key: FactKey {
                    region,
                    tick: fact.tick(),
                    sequence: u64::from(fact.sequence()),
                },
                bytes,
                hash,
            })
        })
        .collect()
}

/// Facts asked of each region: the target shared between the regions.
pub fn region_quota(facts_target: u64, regions: u64) -> u64 {
    facts_target / regions
}

/// Number of leading facts kept for a quota: whole ticks only, so the cut never falls inside a tick.
pub fn ticks_within(facts: &[Written], quota: u64) -> usize {
    let mut kept = 0;
    while (kept as u64) < quota && kept < facts.len() {
        let tick = facts[kept].key.tick;
        while kept < facts.len() && facts[kept].key.tick == tick {
            kept += 1;
        }
    }
    kept
}

/// SHA-256 of the concatenated per-fact hashes: one value that names the content of a region.
pub fn region_digest(facts: &[Written]) -> [u8; 32] {
    let mut all = Vec::with_capacity(facts.len() * 32);
    for fact in facts {
        all.extend_from_slice(&sha256(&fact.bytes));
    }
    sha256(&all)
}
