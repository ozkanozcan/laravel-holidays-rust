//! Japan: national holidays (Act on National Holidays), with substitute holidays (振替休日) for
//! holidays on a Sunday and citizens' holidays (国民の休日) for days between two holidays.
//!
//! The equinox days are set each February by the Cabinet Office from astronomical observation;
//! this module uses the standard approximation valid from 1980 to 2099, which matches every
//! published date in that range so far. The 2020 and 2021 Olympic moves and the one-off imperial
//! ceremony days (1989, 1990, 1993, 2019) are included.

use std::collections::BTreeSet;

use jiff::civil::Weekday;

use crate::holiday::{Holiday, HolidayKind};
use crate::rules::add_days;

use super::prelude::*;

/// Day of March (vernal) or September (autumnal) of the equinox, 1980 to 2099.
fn equinox_day(year: i16, base_micro_days: i64) -> i8 {
    let n = i64::from(year) - 1980;
    let day = (base_micro_days + 242_194 * n).div_euclid(1_000_000) - n.div_euclid(4);

    i8::try_from(day).unwrap_or(20)
}

fn vernal_equinox(year: i16) -> Result<Option<Date>> {
    Ok(Some(Date::new(year, 3, equinox_day(year, 20_843_100))?))
}

fn autumnal_equinox(year: i16) -> Result<Option<Date>> {
    Ok(Some(Date::new(year, 9, equinox_day(year, 23_248_800))?))
}

fn emperors_birthday(year: i16) -> Result<Option<Date>> {
    Ok(match year {
        ..=1988 => Some(Date::new(year, 4, 29)?),
        1989..=2018 => Some(Date::new(year, 12, 23)?),
        2019 => None,
        _ => Some(Date::new(year, 2, 23)?),
    })
}

fn coming_of_age_day(year: i16) -> Result<Option<Date>> {
    Ok(Some(if year >= 2000 {
        Date::new(year, 1, 1)?.nth_weekday_of_month(2, Monday)?
    } else {
        Date::new(year, 1, 15)?
    }))
}

fn marine_day(year: i16) -> Result<Option<Date>> {
    Ok(match year {
        ..=1995 => None,
        1996..=2002 => Some(Date::new(year, 7, 20)?),
        2020 => Some(Date::new(2020, 7, 23)?),
        2021 => Some(Date::new(2021, 7, 22)?),
        _ => Some(Date::new(year, 7, 1)?.nth_weekday_of_month(3, Monday)?),
    })
}

fn mountain_day(year: i16) -> Result<Option<Date>> {
    Ok(match year {
        ..=2015 => None,
        2020 => Some(Date::new(2020, 8, 10)?),
        2021 => Some(Date::new(2021, 8, 8)?),
        _ => Some(Date::new(year, 8, 11)?),
    })
}

fn respect_for_the_aged_day(year: i16) -> Result<Option<Date>> {
    Ok(Some(if year >= 2003 {
        Date::new(year, 9, 1)?.nth_weekday_of_month(3, Monday)?
    } else {
        Date::new(year, 9, 15)?
    }))
}

fn health_and_sports_day(year: i16) -> Result<Option<Date>> {
    Ok(Some(if year >= 2000 {
        Date::new(year, 10, 1)?.nth_weekday_of_month(2, Monday)?
    } else {
        Date::new(year, 10, 10)?
    }))
}

fn sports_day(year: i16) -> Result<Option<Date>> {
    Ok(Some(match year {
        2020 => Date::new(2020, 7, 24)?,
        2021 => Date::new(2021, 7, 23)?,
        _ => Date::new(year, 10, 1)?.nth_weekday_of_month(2, Monday)?,
    }))
}

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "元日", Fixed(1, 1)),
    Rule::new(
        "coming_of_age_day",
        "Coming of Age Day",
        "成人の日",
        Custom(coming_of_age_day),
    ),
    Rule::new(
        "foundation_day",
        "National Foundation Day",
        "建国記念の日",
        Fixed(2, 11),
    ),
    Rule::new(
        "emperors_birthday",
        "The Emperor's Birthday",
        "天皇誕生日",
        Custom(emperors_birthday),
    ),
    Rule::new(
        "vernal_equinox_day",
        "Vernal Equinox Day",
        "春分の日",
        Custom(vernal_equinox),
    ),
    Rule::new("greenery_day", "Greenery Day", "みどりの日", Fixed(4, 29))
        .since(1989)
        .until(2006),
    Rule::new("showa_day", "Showa Day", "昭和の日", Fixed(4, 29)).since(2007),
    Rule::new(
        "enthronement_day",
        "Day of the Emperor's Enthronement",
        "天皇の即位の日",
        Dates(&[Date::constant(2019, 5, 1)]),
    ),
    Rule::new(
        "constitution_day",
        "Constitution Memorial Day",
        "憲法記念日",
        Fixed(5, 3),
    ),
    Rule::new("greenery_day", "Greenery Day", "みどりの日", Fixed(5, 4)).since(2007),
    Rule::new("childrens_day", "Children's Day", "こどもの日", Fixed(5, 5)),
    Rule::new("marine_day", "Marine Day", "海の日", Custom(marine_day)),
    Rule::new("mountain_day", "Mountain Day", "山の日", Custom(mountain_day)),
    Rule::new(
        "respect_for_the_aged_day",
        "Respect for the Aged Day",
        "敬老の日",
        Custom(respect_for_the_aged_day),
    ),
    Rule::new(
        "autumnal_equinox_day",
        "Autumnal Equinox Day",
        "秋分の日",
        Custom(autumnal_equinox),
    ),
    Rule::new(
        "health_and_sports_day",
        "Health and Sports Day",
        "体育の日",
        Custom(health_and_sports_day),
    )
    .until(2019),
    Rule::new("sports_day", "Sports Day", "スポーツの日", Custom(sports_day)).since(2020),
    Rule::new(
        "enthronement_ceremony",
        "Enthronement Ceremony Day",
        "即位礼正殿の儀の行われる日",
        Dates(&[Date::constant(2019, 10, 22)]),
    ),
    Rule::new(
        "imperial_ceremony",
        "Imperial Ceremony",
        "皇室の儀式",
        Dates(&[
            Date::constant(1989, 2, 24),
            Date::constant(1990, 11, 12),
            Date::constant(1993, 6, 9),
        ]),
    ),
    Rule::new("culture_day", "Culture Day", "文化の日", Fixed(11, 3)),
    Rule::new(
        "labour_thanksgiving_day",
        "Labour Thanksgiving Day",
        "勤労感謝の日",
        Fixed(11, 23),
    ),
];

/// Adds substitute holidays (a holiday on Sunday moves its day off to the next day that is not a
/// holiday) and citizens' holidays (a weekday between two national holidays).
fn extras(holidays: &mut Vec<Holiday>, year: i16) -> Result<()> {
    let national: BTreeSet<Date> = holidays.iter().map(|holiday| holiday.date).collect();
    let mut taken = national.clone();
    let mut extra = Vec::new();

    for holiday in holidays
        .iter()
        .filter(|holiday| holiday.date.weekday() == Weekday::Sunday)
    {
        let mut date = add_days(holiday.date, 1)?;

        while taken.contains(&date) {
            date = add_days(date, 1)?;
        }

        taken.insert(date);
        extra.push(entry(
            date,
            "substitute_holiday",
            "Substitute Holiday",
            "振替休日",
            Some(holiday.date),
        ));
    }

    // Citizens' holidays exist since the 1985 amendment.
    for date in national.iter().filter(|_| year >= 1986) {
        let between = add_days(*date, 1)?;

        if !taken.contains(&between) && national.contains(&add_days(*date, 2)?) && between.weekday() != Weekday::Sunday
        {
            taken.insert(between);
            extra.push(entry(
                between,
                "citizens_holiday",
                "Citizens' Holiday",
                "国民の休日",
                None,
            ));
        }
    }

    holidays.extend(extra);

    Ok(())
}

fn entry(
    date: Date,
    key: &'static str,
    name: &'static str,
    local_name: &'static str,
    observed_from: Option<Date>,
) -> Holiday {
    Holiday {
        date,
        key,
        name,
        local_name,
        kind: HolidayKind::Public,
        observed_from,
        regional: false,
    }
}

pub(crate) static DEFINITION: Definition = Definition {
    post: Some(extras),
    ..national("JP", "Japan", "日本", "ja", RULES)
};
