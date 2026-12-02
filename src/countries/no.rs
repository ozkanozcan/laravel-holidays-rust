//! Norway: public holidays (Lov om helligdager og helligdagsfred, and 1 and 17 May). Christmas
//! Eve is a bank closing day.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Første nyttårsdag", Fixed(1, 1)),
    Rule::new("maundy_thursday", "Maundy Thursday", "Skjærtorsdag", Easter(-3)),
    Rule::new("good_friday", "Good Friday", "Langfredag", Easter(-2)),
    Rule::new("easter_sunday", "Easter Sunday", "Første påskedag", Easter(0)),
    Rule::new("easter_monday", "Easter Monday", "Andre påskedag", Easter(1)),
    Rule::new("labour_day", "Labour Day", "Første mai", Fixed(5, 1)),
    Rule::new("constitution_day", "Constitution Day", "Grunnlovsdag", Fixed(5, 17)),
    Rule::new("ascension_day", "Ascension Day", "Kristi himmelfartsdag", Easter(39)),
    Rule::new("whit_sunday", "Whit Sunday", "Første pinsedag", Easter(49)),
    Rule::new("whit_monday", "Whit Monday", "Andre pinsedag", Easter(50)),
    Rule::new("christmas_eve", "Christmas Eve", "Julaften", Fixed(12, 24)).bank(),
    Rule::new("christmas_day", "Christmas Day", "Første juledag", Fixed(12, 25)),
    Rule::new(
        "st_stephens_day",
        "Second Day of Christmas",
        "Andre juledag",
        Fixed(12, 26),
    ),
];

pub(crate) static DEFINITION: Definition = national("NO", "Norway", "Norge", "nb", RULES);
