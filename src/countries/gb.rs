//! United Kingdom: bank holidays as GOV.UK publishes them, for England and Wales (`ENG`),
//! Scotland (`SCT`) and Northern Ireland (`NIR`).
//!
//! A bank holiday on a weekend moves to the next weekday that is not already a bank holiday
//! (the substitute day). One-off bank holidays since 2020 are included. Without a region only the
//! holidays shared by all three are listed.

use super::prelude::*;

const ALL_BUT_SCOTLAND: &[&str] = &["ENG", "NIR"];

fn early_may(year: i16) -> Result<Option<Date>> {
    // Moved to Friday 8 May for the 75th anniversary of VE Day.
    if year == 2020 {
        return Ok(Some(Date::new(2020, 5, 8)?));
    }

    Ok(Some(Date::new(year, 5, 1)?.nth_weekday_of_month(1, Monday)?))
}

fn spring(year: i16) -> Result<Option<Date>> {
    // Moved to Thursday 2 June for the Platinum Jubilee.
    if year == 2022 {
        return Ok(Some(Date::new(2022, 6, 2)?));
    }

    Ok(Some(Date::new(year, 5, 1)?.nth_weekday_of_month(-1, Monday)?))
}

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "New Year's Day", Fixed(1, 1)).observe(Substitute),
    Rule::new("second_january", "2nd January", "2nd January", Fixed(1, 2))
        .observe(Substitute)
        .regions(&["SCT"]),
    Rule::new("st_patricks_day", "St Patrick's Day", "St Patrick's Day", Fixed(3, 17))
        .observe(Substitute)
        .regions(&["NIR"]),
    Rule::new("good_friday", "Good Friday", "Good Friday", Easter(-2)),
    Rule::new("easter_monday", "Easter Monday", "Easter Monday", Easter(1)).regions(ALL_BUT_SCOTLAND),
    Rule::new(
        "early_may_bank_holiday",
        "Early May bank holiday",
        "Early May bank holiday",
        Custom(early_may),
    ),
    Rule::new(
        "spring_bank_holiday",
        "Spring bank holiday",
        "Spring bank holiday",
        Custom(spring),
    ),
    Rule::new(
        "platinum_jubilee",
        "Platinum Jubilee bank holiday",
        "Platinum Jubilee bank holiday",
        Dates(&[Date::constant(2022, 6, 3)]),
    ),
    Rule::new(
        "state_funeral",
        "Bank Holiday for the State Funeral of Queen Elizabeth II",
        "Bank Holiday for the State Funeral of Queen Elizabeth II",
        Dates(&[Date::constant(2022, 9, 19)]),
    ),
    Rule::new(
        "coronation",
        "Bank holiday for the coronation of King Charles III",
        "Bank holiday for the coronation of King Charles III",
        Dates(&[Date::constant(2023, 5, 8)]),
    ),
    Rule::new(
        "world_cup_bank_holiday",
        "World Cup bank holiday",
        "World Cup bank holiday",
        Dates(&[Date::constant(2026, 6, 15)]),
    )
    .regions(&["SCT"]),
    Rule::new(
        "battle_of_the_boyne",
        "Battle of the Boyne (Orangemen's Day)",
        "Battle of the Boyne (Orangemen's Day)",
        Fixed(7, 12),
    )
    .observe(Substitute)
    .regions(&["NIR"]),
    Rule::new(
        "summer_bank_holiday",
        "Summer bank holiday",
        "Summer bank holiday",
        Nth(8, 1, Monday),
    )
    .regions(&["SCT"]),
    Rule::new(
        "summer_bank_holiday",
        "Summer bank holiday",
        "Summer bank holiday",
        Nth(8, -1, Monday),
    )
    .regions(ALL_BUT_SCOTLAND),
    Rule::new("st_andrews_day", "St Andrew's Day", "St Andrew's Day", Fixed(11, 30))
        .observe(Substitute)
        .regions(&["SCT"]),
    Rule::new("christmas_day", "Christmas Day", "Christmas Day", Fixed(12, 25)).observe(Substitute),
    Rule::new("boxing_day", "Boxing Day", "Boxing Day", Fixed(12, 26)).observe(Substitute),
];

pub(crate) static DEFINITION: Definition = Definition {
    regions: &[
        Region {
            code: "ENG",
            name: "England and Wales",
            aliases: &["EAW", "WLS", "ENGLAND", "WALES", "ENGLAND-AND-WALES"],
        },
        Region {
            code: "SCT",
            name: "Scotland",
            aliases: &["SCOTLAND"],
        },
        Region {
            code: "NIR",
            name: "Northern Ireland",
            aliases: &["NI", "NORTHERN-IRELAND"],
        },
    ],
    ..national("GB", "United Kingdom", "United Kingdom", "en", RULES)
};
