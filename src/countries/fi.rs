//! Finland: public holidays. Midsummer Eve and Christmas Eve are not statutory but are days off
//! by custom and collective agreements, so they are bank days.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Uudenvuodenpäivä", Fixed(1, 1)),
    Rule::new("epiphany", "Epiphany", "Loppiainen", Fixed(1, 6)),
    Rule::new("good_friday", "Good Friday", "Pitkäperjantai", Easter(-2)),
    Rule::new("easter_sunday", "Easter Sunday", "Pääsiäispäivä", Easter(0)),
    Rule::new("easter_monday", "Easter Monday", "Toinen pääsiäispäivä", Easter(1)),
    Rule::new("may_day", "May Day", "Vappu", Fixed(5, 1)),
    Rule::new("ascension_day", "Ascension Day", "Helatorstai", Easter(39)),
    Rule::new("whit_sunday", "Whit Sunday", "Helluntaipäivä", Easter(49)),
    Rule::new(
        "midsummer_eve",
        "Midsummer Eve",
        "Juhannusaatto",
        OnOrAfter(6, 19, Friday),
    )
    .bank(),
    Rule::new(
        "midsummer_day",
        "Midsummer Day",
        "Juhannuspäivä",
        OnOrAfter(6, 20, Saturday),
    ),
    Rule::new(
        "all_saints_day",
        "All Saints' Day",
        "Pyhäinpäivä",
        OnOrAfter(10, 31, Saturday),
    ),
    Rule::new("independence_day", "Independence Day", "Itsenäisyyspäivä", Fixed(12, 6)),
    Rule::new("christmas_eve", "Christmas Eve", "Jouluaatto", Fixed(12, 24)).bank(),
    Rule::new("christmas_day", "Christmas Day", "Joulupäivä", Fixed(12, 25)),
    Rule::new("st_stephens_day", "St. Stephen's Day", "Tapaninpäivä", Fixed(12, 26)),
];

pub(crate) static DEFINITION: Definition = national("FI", "Finland", "Suomi", "fi", RULES);
