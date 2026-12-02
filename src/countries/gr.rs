//! Greece: public holidays, with the movable feasts computed from Orthodox Easter.
//!
//! When Labour Day (1 May) falls in Holy Week or on Easter Monday it is moved to the Tuesday after
//! Easter, as the government decided in 2021 and 2024. The move is announced each time, so treat
//! the moved date as a forecast.

use crate::easter::orthodox_easter;
use crate::rules::add_days;

use super::prelude::*;

fn labour_day(year: i16) -> Result<Option<Date>> {
    let may_day = Date::new(year, 5, 1)?;
    let easter = orthodox_easter(year)?;

    if may_day >= add_days(easter, -6)? && may_day <= add_days(easter, 1)? {
        return Ok(Some(add_days(easter, 2)?));
    }

    Ok(Some(may_day))
}

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Πρωτοχρονιά", Fixed(1, 1)),
    Rule::new("epiphany", "Epiphany", "Θεοφάνεια", Fixed(1, 6)),
    Rule::new("clean_monday", "Clean Monday", "Καθαρά Δευτέρα", Orthodox(-48)),
    Rule::new(
        "independence_day",
        "Independence Day and Annunciation",
        "Επέτειος της Επανάστασης του 1821 και Ευαγγελισμός της Θεοτόκου",
        Fixed(3, 25),
    ),
    Rule::new("good_friday", "Good Friday", "Μεγάλη Παρασκευή", Orthodox(-2)),
    Rule::new("easter_sunday", "Easter Sunday", "Κυριακή του Πάσχα", Orthodox(0)),
    Rule::new("easter_monday", "Easter Monday", "Δευτέρα του Πάσχα", Orthodox(1)),
    Rule::new("labour_day", "Labour Day", "Πρωτομαγιά", Custom(labour_day)),
    Rule::new("whit_monday", "Whit Monday", "Αγίου Πνεύματος", Orthodox(50)),
    Rule::new("assumption_day", "Assumption Day", "Κοίμηση της Θεοτόκου", Fixed(8, 15)),
    Rule::new("ochi_day", "Ochi Day", "Επέτειος του Όχι", Fixed(10, 28)),
    Rule::new("christmas_day", "Christmas Day", "Χριστούγεννα", Fixed(12, 25)),
    Rule::new(
        "synaxis_of_the_theotokos",
        "Synaxis of the Theotokos",
        "Σύναξη της Θεοτόκου",
        Fixed(12, 26),
    ),
];

pub(crate) static DEFINITION: Definition = national("GR", "Greece", "Ελλάδα", "el", RULES);
