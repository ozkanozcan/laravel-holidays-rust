//! Poland: public holidays (Ustawa o dniach wolnych od pracy). Christmas Eve is a holiday from
//! 2025.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Nowy Rok", Fixed(1, 1)),
    Rule::new("epiphany", "Epiphany", "Święto Trzech Króli", Fixed(1, 6)).since(2011),
    Rule::new("easter_sunday", "Easter Sunday", "Wielkanoc", Easter(0)),
    Rule::new("easter_monday", "Easter Monday", "Poniedziałek Wielkanocny", Easter(1)),
    Rule::new("labour_day", "Labour Day", "Święto Pracy", Fixed(5, 1)),
    Rule::new(
        "constitution_day",
        "Constitution Day",
        "Święto Konstytucji 3 Maja",
        Fixed(5, 3),
    ),
    Rule::new("whit_sunday", "Whit Sunday", "Zielone Świątki", Easter(49)),
    Rule::new("corpus_christi", "Corpus Christi", "Boże Ciało", Easter(60)),
    Rule::new(
        "assumption_day",
        "Assumption Day",
        "Wniebowzięcie Najświętszej Maryi Panny",
        Fixed(8, 15),
    ),
    Rule::new("all_saints_day", "All Saints' Day", "Wszystkich Świętych", Fixed(11, 1)),
    Rule::new(
        "independence_day",
        "Independence Day",
        "Narodowe Święto Niepodległości",
        Fixed(11, 11),
    ),
    Rule::new(
        "christmas_eve",
        "Christmas Eve",
        "Wigilia Bożego Narodzenia",
        Fixed(12, 24),
    )
    .since(2025),
    Rule::new(
        "christmas_day",
        "Christmas Day",
        "Boże Narodzenie (pierwszy dzień)",
        Fixed(12, 25),
    ),
    Rule::new(
        "st_stephens_day",
        "Second Day of Christmas",
        "Boże Narodzenie (drugi dzień)",
        Fixed(12, 26),
    ),
];

pub(crate) static DEFINITION: Definition = national("PL", "Poland", "Polska", "pl", RULES);
