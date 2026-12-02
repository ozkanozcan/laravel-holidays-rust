//! Germany: nationwide holidays plus the holidays of each Land (`BW`, `BY`, ..., `TH`).
//!
//! Holidays that apply only to some municipalities are not included: Assumption Day in mainly
//! Catholic parts of Bavaria, Corpus Christi in parts of Saxony and Thuringia, and the Augsburg
//! Peace Festival.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Neujahr", Fixed(1, 1)),
    Rule::new("epiphany", "Epiphany", "Heilige Drei Könige", Fixed(1, 6)).regions(&["BW", "BY", "ST"]),
    Rule::new(
        "womens_day",
        "International Women's Day",
        "Internationaler Frauentag",
        Fixed(3, 8),
    )
    .regions(&["BE"])
    .since(2019),
    Rule::new(
        "womens_day",
        "International Women's Day",
        "Internationaler Frauentag",
        Fixed(3, 8),
    )
    .regions(&["MV"])
    .since(2023),
    Rule::new("good_friday", "Good Friday", "Karfreitag", Easter(-2)),
    Rule::new("easter_sunday", "Easter Sunday", "Ostersonntag", Easter(0)).regions(&["BB"]),
    Rule::new("easter_monday", "Easter Monday", "Ostermontag", Easter(1)),
    Rule::new("labour_day", "Labour Day", "Tag der Arbeit", Fixed(5, 1)),
    Rule::new(
        "liberation_day",
        "Day of Liberation",
        "Tag der Befreiung",
        Dates(&[Date::constant(2020, 5, 8), Date::constant(2025, 5, 8)]),
    )
    .regions(&["BE"]),
    Rule::new("ascension_day", "Ascension Day", "Christi Himmelfahrt", Easter(39)),
    Rule::new("whit_sunday", "Whit Sunday", "Pfingstsonntag", Easter(49)).regions(&["BB"]),
    Rule::new("whit_monday", "Whit Monday", "Pfingstmontag", Easter(50)),
    Rule::new("corpus_christi", "Corpus Christi", "Fronleichnam", Easter(60))
        .regions(&["BW", "BY", "HE", "NW", "RP", "SL"]),
    Rule::new("assumption_day", "Assumption Day", "Mariä Himmelfahrt", Fixed(8, 15)).regions(&["SL"]),
    Rule::new(
        "world_childrens_day",
        "World Children's Day",
        "Weltkindertag",
        Fixed(9, 20),
    )
    .regions(&["TH"])
    .since(2019),
    Rule::new(
        "german_unity_day",
        "Day of German Unity",
        "Tag der Deutschen Einheit",
        Fixed(10, 3),
    ),
    Rule::new("reformation_day", "Reformation Day", "Reformationstag", Fixed(10, 31))
        .regions(&["BB", "MV", "SN", "ST", "TH"]),
    Rule::new("reformation_day", "Reformation Day", "Reformationstag", Fixed(10, 31))
        .regions(&["HB", "HH", "NI", "SH"])
        .since(2018),
    Rule::new(
        "reformation_day",
        "Reformation Day",
        "Reformationstag",
        Dates(&[Date::constant(2017, 10, 31)]),
    ),
    Rule::new("all_saints_day", "All Saints' Day", "Allerheiligen", Fixed(11, 1))
        .regions(&["BW", "BY", "NW", "RP", "SL"]),
    Rule::new(
        "repentance_and_prayer_day",
        "Repentance and Prayer Day",
        "Buß- und Bettag",
        OnOrAfter(11, 16, Wednesday),
    )
    .regions(&["SN"]),
    Rule::new("christmas_day", "Christmas Day", "1. Weihnachtstag", Fixed(12, 25)),
    Rule::new(
        "st_stephens_day",
        "St. Stephen's Day",
        "2. Weihnachtstag",
        Fixed(12, 26),
    ),
];

const fn land(code: &'static str, name: &'static str) -> Region {
    Region {
        code,
        name,
        aliases: &[],
    }
}

pub(crate) static DEFINITION: Definition = Definition {
    regions: &[
        land("BW", "Baden-Württemberg"),
        land("BY", "Bavaria"),
        land("BE", "Berlin"),
        land("BB", "Brandenburg"),
        land("HB", "Bremen"),
        land("HH", "Hamburg"),
        land("HE", "Hesse"),
        land("MV", "Mecklenburg-Western Pomerania"),
        land("NI", "Lower Saxony"),
        land("NW", "North Rhine-Westphalia"),
        land("RP", "Rhineland-Palatinate"),
        land("SL", "Saarland"),
        land("SN", "Saxony"),
        land("ST", "Saxony-Anhalt"),
        land("SH", "Schleswig-Holstein"),
        land("TH", "Thuringia"),
    ],
    ..national("DE", "Germany", "Deutschland", "de", RULES)
};
