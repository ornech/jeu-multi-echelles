//! Births, deaths and coming of age of the cohorts (specs/regles/demographie.md): the data of
//! a category, what a cohort keeps from one period to the next, and what an assessment says.
//! The rule computes the flows; the population component holds the state and applies them.

use alloc::string::String;
use serde::Serialize;

use crate::rule::DeclaredFact;

pub(crate) const DUE: &str = "cohort.demography.due";
pub(crate) const ASSESSED: &str = "cohort.demography.assessed";

/// How the residents of a category are born, grow up and die.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Demography {
    pub(crate) birth_rate: i64,
    pub(crate) death_rate: i64,
    pub(crate) childhood_years: i64,
    pub(crate) child_consumption: i64,
    pub(crate) birth_crisis_threshold: i64,
    pub(crate) recoverable_share: i64,
    pub(crate) catch_up_rate: i64,
    pub(crate) birth_reason: String,
    pub(crate) death_reason: String,
}

/// What a cohort keeps between two periods, in billionths of a person.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Carried {
    /// Births missed in crises that may still happen.
    pub(crate) birth_debt: i64,
    pub(crate) birth_rest: i64,
    pub(crate) adult_death_rest: i64,
    pub(crate) child_death_rest: i64,
    pub(crate) coming_of_age_rest: i64,
}

impl Carried {
    /// The fields of a `cohort.demography.due` fact that give this state.
    pub(crate) fn fields(&self) -> [(&'static str, i64); 5] {
        [
            ("birth_debt", self.birth_debt),
            ("birth_rest", self.birth_rest),
            ("adult_death_rest", self.adult_death_rest),
            ("child_death_rest", self.child_death_rest),
            ("coming_of_age_rest", self.coming_of_age_rest),
        ]
    }

    /// Leaves with `count` adults out of `before`: the debt loses the same share.
    pub(crate) fn leave(&mut self, count: i64, before: i64) {
        self.birth_debt -= share(self.birth_debt, count, before);
    }
}

/// `whole × part / total`, rounded down, for a part of a total.
pub(crate) fn share(whole: i64, part: i64, total: i64) -> i64 {
    if total <= 0 {
        return 0;
    }
    // Two 64-bit integers: their product fits 128 bits; a part of the total keeps the
    // quotient within the whole.
    i64::try_from(i128::from(whole) * i128::from(part) / i128::from(total))
        .expect("a part of the whole")
}

/// The flows of a period and the state they leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Outcome {
    pub(crate) births: i64,
    pub(crate) adult_deaths: i64,
    pub(crate) child_deaths: i64,
    pub(crate) coming_of_age: i64,
    pub(crate) carried: Carried,
}

impl Outcome {
    /// What a `cohort.demography.assessed` fact says; `None` when a field is missing.
    pub(crate) fn read(assessed: &DeclaredFact) -> Option<Self> {
        let field = |name: &str| assessed.fields.get(name).copied();
        Some(Self {
            births: field("births")?,
            adult_deaths: field("adult_deaths")?,
            child_deaths: field("child_deaths")?,
            coming_of_age: field("coming_of_age")?,
            carried: Carried {
                birth_debt: field("birth_debt")?,
                birth_rest: field("birth_rest")?,
                adult_death_rest: field("adult_death_rest")?,
                child_death_rest: field("child_death_rest")?,
                coming_of_age_rest: field("coming_of_age_rest")?,
            },
        })
    }
}

/// What the evaluation of a cohort waits for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Pending {
    /// The assessment answering this `cohort.demography.due` fact.
    Assessment(String),
    /// The application of this assessment fact.
    Application {
        assessment: String,
        outcome: Outcome,
    },
}
