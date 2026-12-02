//! Denmark: public holidays (helligdage). Great Prayer Day was abolished from 2024. Danmarks
//! Nationalbank's closing days (the day after Ascension, Constitution Day, Christmas Eve and New
//! Year's Eve) are bank days.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Nytårsdag", Fixed(1, 1)),
    Rule::new("maundy_thursday", "Maundy Thursday", "Skærtorsdag", Easter(-3)),
    Rule::new("good_friday", "Good Friday", "Langfredag", Easter(-2)),
    Rule::new("easter_sunday", "Easter Sunday", "Påskedag", Easter(0)),
    Rule::new("easter_monday", "Easter Monday", "2. påskedag", Easter(1)),
    Rule::new("great_prayer_day", "Great Prayer Day", "Store bededag", Easter(26)).until(2023),
    Rule::new("ascension_day", "Ascension Day", "Kristi himmelfartsdag", Easter(39)),
    Rule::new("day_after_ascension", "Bank Closing Day", "Banklukkedag", Easter(40)).bank(),
    Rule::new("constitution_day", "Constitution Day", "Grundlovsdag", Fixed(6, 5)).bank(),
    Rule::new("whit_sunday", "Whit Sunday", "Pinsedag", Easter(49)),
    Rule::new("whit_monday", "Whit Monday", "2. pinsedag", Easter(50)),
    Rule::new("christmas_eve", "Christmas Eve", "Juleaftensdag", Fixed(12, 24)).bank(),
    Rule::new("christmas_day", "Christmas Day", "Juledag", Fixed(12, 25)),
    Rule::new(
        "st_stephens_day",
        "Second Day of Christmas",
        "2. juledag",
        Fixed(12, 26),
    ),
    Rule::new("new_years_eve", "New Year's Eve", "Nytårsaftensdag", Fixed(12, 31)).bank(),
];

pub(crate) static DEFINITION: Definition = national("DK", "Denmark", "Danmark", "da", RULES);
