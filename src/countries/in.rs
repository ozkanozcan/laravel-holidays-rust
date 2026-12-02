//! India: the three national holidays fixed by the central government: Republic Day,
//! Independence Day and Gandhi Jayanti.
//!
//! Every other holiday is declared yearly by the central government (for its offices) or by each
//! state, and most follow lunar calendars, so they are not modelled in this version.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("republic_day", "Republic Day", "गणतंत्र दिवस", Fixed(1, 26)),
    Rule::new("independence_day", "Independence Day", "स्वतंत्रता दिवस", Fixed(8, 15)),
    Rule::new("gandhi_jayanti", "Gandhi Jayanti", "गांधी जयंती", Fixed(10, 2)),
];

pub(crate) static DEFINITION: Definition = national("IN", "India", "भारत", "hi", RULES);
