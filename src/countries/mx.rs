//! Mexico: mandatory rest days of the Ley Federal del Trabajo (article 74), with the Monday rules
//! in force since 2006. Days the banking regulator (CNBV) closes banks on (Holy Thursday, Good
//! Friday, All Souls' Day and Our Lady of Guadalupe) are bank days.
//!
//! Federal and local election days, also rest days, are not included.

use super::prelude::*;

fn transfer_of_power(year: i16) -> Result<Option<Date>> {
    // Every six years: 1 October from 2024, 1 December before.
    if year >= 2024 && (year - 2024) % 6 == 0 {
        return Ok(Some(Date::new(year, 10, 1)?));
    }

    if year <= 2018 && (2018 - year) % 6 == 0 {
        return Ok(Some(Date::new(year, 12, 1)?));
    }

    Ok(None)
}

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Año Nuevo", Fixed(1, 1)),
    Rule::new(
        "constitution_day",
        "Constitution Day",
        "Día de la Constitución",
        Nth(2, 1, Monday),
    ),
    Rule::new(
        "benito_juarez_day",
        "Benito Juárez's Birthday",
        "Natalicio de Benito Juárez",
        Nth(3, 3, Monday),
    ),
    Rule::new("maundy_thursday", "Maundy Thursday", "Jueves Santo", Easter(-3)).bank(),
    Rule::new("good_friday", "Good Friday", "Viernes Santo", Easter(-2)).bank(),
    Rule::new("labour_day", "Labour Day", "Día del Trabajo", Fixed(5, 1)),
    Rule::new(
        "independence_day",
        "Independence Day",
        "Día de la Independencia",
        Fixed(9, 16),
    ),
    Rule::new(
        "transfer_of_power",
        "Transfer of Federal Executive Power",
        "Transmisión del Poder Ejecutivo Federal",
        Custom(transfer_of_power),
    ),
    Rule::new("all_souls_day", "All Souls' Day", "Día de Muertos", Fixed(11, 2)).bank(),
    Rule::new(
        "revolution_day",
        "Revolution Day",
        "Día de la Revolución",
        Nth(11, 3, Monday),
    ),
    Rule::new(
        "our_lady_of_guadalupe",
        "Our Lady of Guadalupe",
        "Día de la Virgen de Guadalupe",
        Fixed(12, 12),
    )
    .bank(),
    Rule::new("christmas_day", "Christmas Day", "Navidad", Fixed(12, 25)),
];

pub(crate) static DEFINITION: Definition = national("MX", "Mexico", "México", "es", RULES);
