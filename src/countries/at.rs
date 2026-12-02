//! Austria: public holidays of the Arbeitsruhegesetz (section 7). Patron saints' days of the
//! Länder are school holidays only and are not included.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Neujahr", Fixed(1, 1)),
    Rule::new("epiphany", "Epiphany", "Heilige Drei Könige", Fixed(1, 6)),
    Rule::new("easter_sunday", "Easter Sunday", "Ostersonntag", Easter(0)),
    Rule::new("easter_monday", "Easter Monday", "Ostermontag", Easter(1)),
    Rule::new("labour_day", "National Holiday", "Staatsfeiertag", Fixed(5, 1)),
    Rule::new("ascension_day", "Ascension Day", "Christi Himmelfahrt", Easter(39)),
    Rule::new("whit_sunday", "Whit Sunday", "Pfingstsonntag", Easter(49)),
    Rule::new("whit_monday", "Whit Monday", "Pfingstmontag", Easter(50)),
    Rule::new("corpus_christi", "Corpus Christi", "Fronleichnam", Easter(60)),
    Rule::new("assumption_day", "Assumption Day", "Mariä Himmelfahrt", Fixed(8, 15)),
    Rule::new("national_day", "National Day", "Nationalfeiertag", Fixed(10, 26)),
    Rule::new("all_saints_day", "All Saints' Day", "Allerheiligen", Fixed(11, 1)),
    Rule::new(
        "immaculate_conception",
        "Immaculate Conception",
        "Mariä Empfängnis",
        Fixed(12, 8),
    ),
    Rule::new("christmas_day", "Christmas Day", "Christtag", Fixed(12, 25)),
    Rule::new("st_stephens_day", "St. Stephen's Day", "Stefanitag", Fixed(12, 26)),
];

pub(crate) static DEFINITION: Definition = national("AT", "Austria", "Österreich", "de", RULES);
