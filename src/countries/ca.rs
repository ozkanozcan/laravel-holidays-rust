//! Canada: the federal general holidays of the Canada Labour Code (section 166). Names in the
//! local language are the federal French names.
//!
//! Fixed-date holidays on a weekend move to the next weekday that is not already a holiday, as in
//! the federal public service. Provincial holidays (Family Day, Civic Holiday, Saint-Jean-Baptiste
//! and others) are not included.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Jour de l'An", Fixed(1, 1)).observe(Substitute),
    Rule::new("good_friday", "Good Friday", "Vendredi saint", Easter(-2)),
    // The Monday before 25 May.
    Rule::new(
        "victoria_day",
        "Victoria Day",
        "Fête de Victoria",
        OnOrAfter(5, 18, Monday),
    ),
    Rule::new("canada_day", "Canada Day", "Fête du Canada", Fixed(7, 1)).observe(Substitute),
    Rule::new("labour_day", "Labour Day", "Fête du Travail", Nth(9, 1, Monday)),
    Rule::new(
        "truth_and_reconciliation_day",
        "National Day for Truth and Reconciliation",
        "Journée nationale de la vérité et de la réconciliation",
        Fixed(9, 30),
    )
    .observe(Substitute)
    .since(2021),
    Rule::new(
        "thanksgiving_day",
        "Thanksgiving Day",
        "Action de grâces",
        Nth(10, 2, Monday),
    ),
    Rule::new("remembrance_day", "Remembrance Day", "Jour du Souvenir", Fixed(11, 11)).observe(Substitute),
    Rule::new("christmas_day", "Christmas Day", "Noël", Fixed(12, 25)).observe(Substitute),
    Rule::new("boxing_day", "Boxing Day", "Lendemain de Noël", Fixed(12, 26)).observe(Substitute),
];

pub(crate) static DEFINITION: Definition = national("CA", "Canada", "Canada", "fr", RULES);
