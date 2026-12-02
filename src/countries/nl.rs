//! The Netherlands: the official public holidays (Algemene termijnenwet).
//!
//! Good Friday and Liberation Day are listed as observances: whether they are days off depends on
//! the collective labour agreement.

use super::prelude::*;

fn kings_day(year: i16) -> Result<Option<Date>> {
    // Queen's Day on 30 April until 2013; King's Day on 27 April since 2014.
    // Both move to the Saturday before when they fall on a Sunday.
    let day = if year >= 2014 { 27 } else { 30 };
    let date = Date::new(year, 4, day)?;

    Ok(Some(if date.weekday() == jiff::civil::Weekday::Sunday {
        date.yesterday()?
    } else {
        date
    }))
}

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Nieuwjaarsdag", Fixed(1, 1)),
    Rule::new("good_friday", "Good Friday", "Goede Vrijdag", Easter(-2)).observance(),
    Rule::new("easter_sunday", "Easter Sunday", "Eerste Paasdag", Easter(0)),
    Rule::new("easter_monday", "Easter Monday", "Tweede Paasdag", Easter(1)),
    Rule::new("kings_day", "King's Day", "Koningsdag", Custom(kings_day)),
    Rule::new("liberation_day", "Liberation Day", "Bevrijdingsdag", Fixed(5, 5)).observance(),
    Rule::new("ascension_day", "Ascension Day", "Hemelvaartsdag", Easter(39)),
    Rule::new("whit_sunday", "Whit Sunday", "Eerste Pinksterdag", Easter(49)),
    Rule::new("whit_monday", "Whit Monday", "Tweede Pinksterdag", Easter(50)),
    Rule::new("christmas_day", "Christmas Day", "Eerste Kerstdag", Fixed(12, 25)),
    Rule::new(
        "st_stephens_day",
        "Second Day of Christmas",
        "Tweede Kerstdag",
        Fixed(12, 26),
    ),
];

pub(crate) static DEFINITION: Definition = national("NL", "Netherlands", "Nederland", "nl", RULES);
