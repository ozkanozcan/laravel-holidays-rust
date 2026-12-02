//! Australia: the national public holidays observed in every state and territory. A weekend New
//! Year's Day, Australia Day, Christmas Day or Boxing Day moves to the next weekday that is not
//! already a holiday. Anzac Day does not move nationally.
//!
//! State holidays (Labour Day, the King's Birthday, Easter Saturday, Melbourne Cup and others)
//! are not included.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "New Year's Day", Fixed(1, 1)).observe(Substitute),
    Rule::new("australia_day", "Australia Day", "Australia Day", Fixed(1, 26)).observe(Substitute),
    Rule::new("good_friday", "Good Friday", "Good Friday", Easter(-2)),
    Rule::new("easter_monday", "Easter Monday", "Easter Monday", Easter(1)),
    Rule::new("anzac_day", "Anzac Day", "Anzac Day", Fixed(4, 25)),
    Rule::new("christmas_day", "Christmas Day", "Christmas Day", Fixed(12, 25)).observe(Substitute),
    Rule::new("boxing_day", "Boxing Day", "Boxing Day", Fixed(12, 26)).observe(Substitute),
];

pub(crate) static DEFINITION: Definition = national("AU", "Australia", "Australia", "en", RULES);
