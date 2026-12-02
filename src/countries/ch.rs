//! Switzerland: the holidays observed in every canton. Only 1 August is federal law; New Year's
//! Day, Ascension Day and Christmas Day are holidays in all 26 cantons.
//!
//! Every other holiday (Good Friday, Easter Monday, Whit Monday, 2 January, 26 December, Catholic
//! feasts, Geneva's and Neuchâtel's days and more) is cantonal and not modelled in this version.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Neujahr", Fixed(1, 1)),
    Rule::new("ascension_day", "Ascension Day", "Auffahrt", Easter(39)),
    Rule::new("national_day", "Swiss National Day", "Bundesfeier", Fixed(8, 1)),
    Rule::new("christmas_day", "Christmas Day", "Weihnachten", Fixed(12, 25)),
];

pub(crate) static DEFINITION: Definition = national("CH", "Switzerland", "Schweiz", "de", RULES);
