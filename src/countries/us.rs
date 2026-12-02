//! United States: federal holidays (5 U.S.C. 6103), observed on the Friday before a Saturday and
//! the Monday after a Sunday, as the Office of Personnel Management lists them.
//!
//! Inauguration Day (Washington, DC area only) is not included.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "New Year's Day", Fixed(1, 1)).observe(NearestWeekday),
    Rule::new(
        "martin_luther_king_jr_day",
        "Birthday of Martin Luther King, Jr.",
        "Birthday of Martin Luther King, Jr.",
        Nth(1, 3, Monday),
    ),
    Rule::new(
        "washingtons_birthday",
        "Washington's Birthday",
        "Washington's Birthday",
        Nth(2, 3, Monday),
    ),
    Rule::new("memorial_day", "Memorial Day", "Memorial Day", Nth(5, -1, Monday)),
    Rule::new(
        "juneteenth",
        "Juneteenth National Independence Day",
        "Juneteenth National Independence Day",
        Fixed(6, 19),
    )
    .observe(NearestWeekday)
    .since(2021),
    Rule::new("independence_day", "Independence Day", "Independence Day", Fixed(7, 4)).observe(NearestWeekday),
    Rule::new("labor_day", "Labor Day", "Labor Day", Nth(9, 1, Monday)),
    Rule::new("columbus_day", "Columbus Day", "Columbus Day", Nth(10, 2, Monday)),
    Rule::new("veterans_day", "Veterans Day", "Veterans Day", Fixed(11, 11)).observe(NearestWeekday),
    Rule::new(
        "thanksgiving_day",
        "Thanksgiving Day",
        "Thanksgiving Day",
        Nth(11, 4, Thursday),
    ),
    Rule::new("christmas_day", "Christmas Day", "Christmas Day", Fixed(12, 25)).observe(NearestWeekday),
];

pub(crate) static DEFINITION: Definition = national("US", "United States", "United States", "en", RULES);
