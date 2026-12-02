//! Italy: national holidays (Law 260/1949 and later amendments), including St Francis of Assisi
//! on 4 October from 2026.
//!
//! Patron saints' days of each city are not included.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Capodanno", Fixed(1, 1)),
    Rule::new("epiphany", "Epiphany", "Epifania", Fixed(1, 6)),
    Rule::new("easter_sunday", "Easter Sunday", "Pasqua", Easter(0)),
    Rule::new("easter_monday", "Easter Monday", "Lunedì dell'Angelo", Easter(1)),
    Rule::new(
        "liberation_day",
        "Liberation Day",
        "Festa della Liberazione",
        Fixed(4, 25),
    ),
    Rule::new("labour_day", "Labour Day", "Festa del Lavoro", Fixed(5, 1)),
    Rule::new("republic_day", "Republic Day", "Festa della Repubblica", Fixed(6, 2)),
    Rule::new("assumption_day", "Assumption Day", "Ferragosto", Fixed(8, 15)),
    Rule::new(
        "st_francis_day",
        "St. Francis of Assisi's Day",
        "San Francesco d'Assisi",
        Fixed(10, 4),
    )
    .since(2026),
    Rule::new("all_saints_day", "All Saints' Day", "Tutti i Santi", Fixed(11, 1)),
    Rule::new(
        "immaculate_conception",
        "Immaculate Conception",
        "Immacolata Concezione",
        Fixed(12, 8),
    ),
    Rule::new("christmas_day", "Christmas Day", "Natale", Fixed(12, 25)),
    Rule::new("st_stephens_day", "St. Stephen's Day", "Santo Stefano", Fixed(12, 26)),
];

pub(crate) static DEFINITION: Definition = national("IT", "Italy", "Italia", "it", RULES);
