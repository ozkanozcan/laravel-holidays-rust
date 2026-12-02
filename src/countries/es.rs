//! Spain: the national holidays common to every autonomous community.
//!
//! Each year the communities add or swap regional days and may move a national holiday that falls
//! on a Sunday; those choices are published yearly in the BOE and are not modelled.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Año Nuevo", Fixed(1, 1)),
    Rule::new("epiphany", "Epiphany", "Epifanía del Señor", Fixed(1, 6)),
    Rule::new("good_friday", "Good Friday", "Viernes Santo", Easter(-2)),
    Rule::new("labour_day", "Labour Day", "Fiesta del Trabajo", Fixed(5, 1)),
    Rule::new(
        "assumption_day",
        "Assumption Day",
        "Asunción de la Virgen",
        Fixed(8, 15),
    ),
    Rule::new(
        "national_day",
        "National Day of Spain",
        "Fiesta Nacional de España",
        Fixed(10, 12),
    ),
    Rule::new("all_saints_day", "All Saints' Day", "Todos los Santos", Fixed(11, 1)),
    Rule::new(
        "constitution_day",
        "Constitution Day",
        "Día de la Constitución Española",
        Fixed(12, 6),
    ),
    Rule::new(
        "immaculate_conception",
        "Immaculate Conception",
        "Inmaculada Concepción",
        Fixed(12, 8),
    ),
    Rule::new("christmas_day", "Christmas Day", "Natividad del Señor", Fixed(12, 25)),
];

pub(crate) static DEFINITION: Definition = national("ES", "Spain", "España", "es", RULES);
