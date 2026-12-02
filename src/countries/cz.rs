//! Czechia: public holidays (Act No. 245/2000 Coll.). Good Friday is a holiday from 2016.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new(
        "new_years_day",
        "Restoration Day of the Independent Czech State; New Year's Day",
        "Den obnovy samostatného českého státu; Nový rok",
        Fixed(1, 1),
    ),
    Rule::new("good_friday", "Good Friday", "Velký pátek", Easter(-2)).since(2016),
    Rule::new("easter_monday", "Easter Monday", "Velikonoční pondělí", Easter(1)),
    Rule::new("labour_day", "Labour Day", "Svátek práce", Fixed(5, 1)),
    Rule::new("victory_day", "Victory Day", "Den vítězství", Fixed(5, 8)),
    Rule::new(
        "saints_cyril_and_methodius_day",
        "Saints Cyril and Methodius Day",
        "Den slovanských věrozvěstů Cyrila a Metoděje",
        Fixed(7, 5),
    ),
    Rule::new(
        "jan_hus_day",
        "Jan Hus Day",
        "Den upálení mistra Jana Husa",
        Fixed(7, 6),
    ),
    Rule::new(
        "statehood_day",
        "St. Wenceslas Day (Czech Statehood Day)",
        "Den české státnosti",
        Fixed(9, 28),
    ),
    Rule::new(
        "independence_day",
        "Independent Czechoslovak State Day",
        "Den vzniku samostatného československého státu",
        Fixed(10, 28),
    ),
    Rule::new(
        "freedom_and_democracy_day",
        "Struggle for Freedom and Democracy Day",
        "Den boje za svobodu a demokracii",
        Fixed(11, 17),
    ),
    Rule::new("christmas_eve", "Christmas Eve", "Štědrý den", Fixed(12, 24)),
    Rule::new("christmas_day", "Christmas Day", "1. svátek vánoční", Fixed(12, 25)),
    Rule::new(
        "st_stephens_day",
        "St. Stephen's Day",
        "2. svátek vánoční",
        Fixed(12, 26),
    ),
];

pub(crate) static DEFINITION: Definition = national("CZ", "Czechia", "Česko", "cs", RULES);
