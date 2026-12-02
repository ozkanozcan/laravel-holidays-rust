//! Ireland: public holidays (Organisation of Working Time Act 1997, Schedule 2). Names are in
//! Irish. Good Friday is not a public holiday but banks close, so it is a bank day.
//!
//! Irish law gives no automatic substitute day when a public holiday falls on a weekend, so
//! none is added.

use super::prelude::*;

fn st_brigids_day(year: i16) -> Result<Option<Date>> {
    // The first Monday in February, or 1 February when that is a Friday.
    let first = Date::new(year, 2, 1)?;

    Ok(Some(if first.weekday() == Friday {
        first
    } else {
        on_or_after(first, Monday)?
    }))
}

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Lá Caille", Fixed(1, 1)),
    Rule::new(
        "st_brigids_day",
        "Saint Brigid's Day",
        "Lá Fhéile Bríde",
        Custom(st_brigids_day),
    )
    .since(2023),
    Rule::new(
        "st_patricks_day",
        "Saint Patrick's Day",
        "Lá Fhéile Pádraig",
        Fixed(3, 17),
    ),
    Rule::new("good_friday", "Good Friday", "Aoine an Chéasta", Easter(-2)).bank(),
    Rule::new("easter_monday", "Easter Monday", "Luan Cásca", Easter(1)),
    Rule::new("may_day", "May Day", "Lá Bealtaine", Nth(5, 1, Monday)),
    Rule::new(
        "june_holiday",
        "June Holiday",
        "Lá Saoire i mí an Mheithimh",
        Nth(6, 1, Monday),
    ),
    Rule::new(
        "august_holiday",
        "August Holiday",
        "Lá Saoire i mí Lúnasa",
        Nth(8, 1, Monday),
    ),
    Rule::new(
        "october_holiday",
        "October Holiday",
        "Lá Saoire i mí Dheireadh Fómhair",
        Nth(10, -1, Monday),
    ),
    Rule::new("christmas_day", "Christmas Day", "Lá Nollag", Fixed(12, 25)),
    Rule::new(
        "st_stephens_day",
        "Saint Stephen's Day",
        "Lá Fhéile Stiofáin",
        Fixed(12, 26),
    ),
];

pub(crate) static DEFINITION: Definition = national("IE", "Ireland", "Éire", "ga", RULES);
