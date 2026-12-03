//! Amendment facts: the only way to correct a value of a loaded world
//! (specs/noyau/etats-marines-et-attitudes-de-depart.md, section 6).

use std::collections::BTreeMap;

/// A dated correction of one value, with its author and its reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Amendment {
    pub entity: String,
    pub field: String,
    pub value: i64,
    pub author: String,
    pub reason: String,
}

/// The amendments in the order they were recorded, and the values they give.
#[derive(Debug, Default)]
pub struct AmendmentLog {
    entries: Vec<Amendment>,
    values: BTreeMap<(String, String), i64>,
}

impl AmendmentLog {
    /// Records the amendment, or refuses it with its reason.
    pub fn record(&mut self, amendment: Amendment) -> Result<(), &'static str> {
        if amendment.author.is_empty() {
            return Err("auteur-manquant");
        }
        if amendment.reason.is_empty() {
            return Err("motif-manquant");
        }
        self.values.insert(
            (amendment.entity.clone(), amendment.field.clone()),
            amendment.value,
        );
        self.entries.push(amendment);
        Ok(())
    }

    /// The current value of a field, if an amendment gave one.
    pub fn value(&self, entity: &str, field: &str) -> Option<i64> {
        self.values
            .get(&(entity.to_string(), field.to_string()))
            .copied()
    }

    pub fn entries(&self) -> &[Amendment] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amendment(value: i64, reason: &str) -> Amendment {
        Amendment {
            entity: "tycho".into(),
            field: "customs_duty_permille".into(),
            value,
            author: "JF".into(),
            reason: reason.into(),
        }
    }

    #[test]
    fn last_amendment_wins_and_a_refused_one_changes_nothing() {
        let mut log = AmendmentLog::default();
        log.record(amendment(50, "départ")).unwrap();
        log.record(amendment(80, "correction")).unwrap();
        assert_eq!(log.record(amendment(10, "")), Err("motif-manquant"));
        assert_eq!(log.value("tycho", "customs_duty_permille"), Some(80));
        assert_eq!(log.entries().len(), 2);
    }
}
