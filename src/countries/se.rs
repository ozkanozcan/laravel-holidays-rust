//! Sweden: public holidays (Lag om allmänna helgdagar). Midsummer Eve, Christmas Eve and New
//! Year's Eve are not public holidays but are days off for most employers and banks, so they are
//! bank days.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Nyårsdagen", Fixed(1, 1)),
    Rule::new("epiphany", "Epiphany", "Trettondedag jul", Fixed(1, 6)),
    Rule::new("good_friday", "Good Friday", "Långfredagen", Easter(-2)),
    Rule::new("easter_sunday", "Easter Sunday", "Påskdagen", Easter(0)),
    Rule::new("easter_monday", "Easter Monday", "Annandag påsk", Easter(1)),
    Rule::new("may_day", "May Day", "Första maj", Fixed(5, 1)),
    Rule::new("ascension_day", "Ascension Day", "Kristi himmelsfärdsdag", Easter(39)),
    Rule::new(
        "national_day",
        "National Day of Sweden",
        "Sveriges nationaldag",
        Fixed(6, 6),
    )
    .since(2005),
    Rule::new("whit_sunday", "Whit Sunday", "Pingstdagen", Easter(49)),
    Rule::new(
        "midsummer_eve",
        "Midsummer Eve",
        "Midsommarafton",
        OnOrAfter(6, 19, Friday),
    )
    .bank(),
    Rule::new(
        "midsummer_day",
        "Midsummer Day",
        "Midsommardagen",
        OnOrAfter(6, 20, Saturday),
    ),
    Rule::new(
        "all_saints_day",
        "All Saints' Day",
        "Alla helgons dag",
        OnOrAfter(10, 31, Saturday),
    ),
    Rule::new("christmas_eve", "Christmas Eve", "Julafton", Fixed(12, 24)).bank(),
    Rule::new("christmas_day", "Christmas Day", "Juldagen", Fixed(12, 25)),
    Rule::new(
        "st_stephens_day",
        "Second Day of Christmas",
        "Annandag jul",
        Fixed(12, 26),
    ),
    Rule::new("new_years_eve", "New Year's Eve", "Nyårsafton", Fixed(12, 31)).bank(),
];

pub(crate) static DEFINITION: Definition = national("SE", "Sweden", "Sverige", "sv", RULES);
