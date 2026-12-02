//! France: the eleven national holidays of the Code du travail (article L3133-1), plus Good
//! Friday and St Stephen's Day in Alsace-Moselle (`AM`, also `57`, `67`, `68`).
//!
//! Overseas departments' abolition-of-slavery days are not included.

use super::prelude::*;

const ALSACE_MOSELLE: &[&str] = &["AM"];

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Jour de l'an", Fixed(1, 1)),
    Rule::new("good_friday", "Good Friday", "Vendredi saint", Easter(-2)).regions(ALSACE_MOSELLE),
    Rule::new("easter_monday", "Easter Monday", "Lundi de Pâques", Easter(1)),
    Rule::new("labour_day", "Labour Day", "Fête du Travail", Fixed(5, 1)),
    Rule::new(
        "victory_in_europe_day",
        "Victory in Europe Day",
        "Victoire 1945",
        Fixed(5, 8),
    ),
    Rule::new("ascension_day", "Ascension Day", "Ascension", Easter(39)),
    Rule::new("whit_monday", "Whit Monday", "Lundi de Pentecôte", Easter(50)),
    Rule::new("bastille_day", "Bastille Day", "Fête nationale", Fixed(7, 14)),
    Rule::new("assumption_day", "Assumption Day", "Assomption", Fixed(8, 15)),
    Rule::new("all_saints_day", "All Saints' Day", "Toussaint", Fixed(11, 1)),
    Rule::new("armistice_day", "Armistice Day", "Armistice 1918", Fixed(11, 11)),
    Rule::new("christmas_day", "Christmas Day", "Noël", Fixed(12, 25)),
    Rule::new("st_stephens_day", "St. Stephen's Day", "Saint-Étienne", Fixed(12, 26)).regions(ALSACE_MOSELLE),
];

pub(crate) static DEFINITION: Definition = Definition {
    regions: &[Region {
        code: "AM",
        name: "Alsace-Moselle",
        aliases: &["57", "67", "68", "ALSACE-MOSELLE"],
    }],
    ..national("FR", "France", "France", "fr", RULES)
};
