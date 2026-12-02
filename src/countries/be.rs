//! Belgium: the ten legal public holidays (Royal Decree of 18 April 1974), with Easter Sunday and
//! Whit Sunday. Names are in Dutch.
//!
//! Banking-sector closing days (Good Friday, the day after Ascension, 26 December) and community
//! holidays are not included.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Nieuwjaar", Fixed(1, 1)),
    Rule::new("easter_sunday", "Easter Sunday", "Pasen", Easter(0)),
    Rule::new("easter_monday", "Easter Monday", "Paasmaandag", Easter(1)),
    Rule::new("labour_day", "Labour Day", "Dag van de Arbeid", Fixed(5, 1)),
    Rule::new(
        "ascension_day",
        "Ascension Day",
        "Onze-Lieve-Heer-Hemelvaart",
        Easter(39),
    ),
    Rule::new("whit_sunday", "Whit Sunday", "Pinksteren", Easter(49)),
    Rule::new("whit_monday", "Whit Monday", "Pinkstermaandag", Easter(50)),
    Rule::new(
        "national_day",
        "Belgian National Day",
        "Nationale feestdag",
        Fixed(7, 21),
    ),
    Rule::new(
        "assumption_day",
        "Assumption Day",
        "Onze-Lieve-Vrouw-Hemelvaart",
        Fixed(8, 15),
    ),
    Rule::new("all_saints_day", "All Saints' Day", "Allerheiligen", Fixed(11, 1)),
    Rule::new("armistice_day", "Armistice Day", "Wapenstilstand", Fixed(11, 11)),
    Rule::new("christmas_day", "Christmas Day", "Kerstmis", Fixed(12, 25)),
];

pub(crate) static DEFINITION: Definition = national("BE", "Belgium", "België", "nl", RULES);
