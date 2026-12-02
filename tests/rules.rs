//! Rule engine edge cases: Easter computus, observed and substitute days, lunar table range,
//! business days and the public API.

use jiff::civil::{Date, Weekday, date};
use laravel_holidays::islamic::{DIYANET, IslamicFeast};
use laravel_holidays::{Calendar, Country, Error, HolidayKind, Weekend, easter, orthodox_easter};

type TestResult = Result<(), Error>;

fn keys_on(calendar: Calendar, day: Date) -> Result<Vec<&'static str>, Error> {
    Ok(calendar.holidays_on(day)?.iter().map(|holiday| holiday.key).collect())
}

#[test]
fn western_easter_matches_known_dates() -> TestResult {
    for (year, month, day) in [
        (2008, 3, 23),
        (2011, 4, 24),
        (2019, 4, 21),
        (2024, 3, 31),
        (2025, 4, 20),
        (2026, 4, 5),
        (2027, 3, 28),
        (2038, 4, 25),
    ] {
        assert_eq!(easter(year)?, date(year, month, day), "Easter {year}");
    }

    Ok(())
}

#[test]
fn orthodox_easter_matches_known_dates() -> TestResult {
    for (year, month, day) in [
        (2018, 4, 8),
        (2021, 5, 2),
        (2023, 4, 16),
        (2024, 5, 5),
        (2025, 4, 20),
        (2026, 4, 12),
        (2027, 5, 2),
    ] {
        assert_eq!(orthodox_easter(year)?, date(year, month, day), "Orthodox Easter {year}");
    }

    Ok(())
}

#[test]
fn western_and_orthodox_easter_coincide_in_2025_and_differ_in_2026() -> TestResult {
    assert_eq!(easter(2025)?, orthodox_easter(2025)?);
    assert_eq!(easter(2026)?, date(2026, 4, 5));
    assert_eq!(orthodox_easter(2026)?, date(2026, 4, 12));

    let greece = Calendar::new(Country::Greece);
    assert_eq!(keys_on(greece, date(2026, 4, 10))?, ["good_friday"]);
    assert!(!greece.is_holiday(date(2026, 4, 3))?);

    Ok(())
}

#[test]
fn greek_labour_day_moves_out_of_easter_week() -> TestResult {
    let greece = Calendar::new(Country::Greece);

    // Orthodox Easter 2024 was 5 May; Labour Day moved to Tuesday 7 May.
    assert_eq!(keys_on(greece, date(2024, 5, 7))?, ["labour_day"]);
    assert!(keys_on(greece, date(2024, 5, 1))?.is_empty());

    // Orthodox Easter 2021 was 2 May; Labour Day moved to Tuesday 4 May.
    assert_eq!(keys_on(greece, date(2021, 5, 4))?, ["labour_day"]);

    Ok(())
}

#[test]
fn us_holidays_on_a_weekend_are_observed_on_the_nearest_weekday() -> TestResult {
    let us = Calendar::new(Country::UnitedStates);

    // Saturday 4 July 2026 is observed on Friday 3 July.
    let independence = us.holiday(date(2026, 7, 3))?.ok_or(Error::Date("missing".into()))?;
    assert_eq!(independence.key, "independence_day");
    assert_eq!(independence.observed_from, Some(date(2026, 7, 4)));
    assert!(us.holidays_on(date(2026, 7, 4))?.is_empty());

    // Sunday 25 December 2022 was observed on Monday 26 December.
    assert_eq!(keys_on(us, date(2022, 12, 26))?, ["christmas_day"]);

    Ok(())
}

#[test]
fn us_new_years_day_on_saturday_is_observed_the_year_before() -> TestResult {
    let us = Calendar::new(Country::UnitedStates);

    // 1 January 2022 was a Saturday: the holiday was Friday 31 December 2021.
    let last = us.holidays(2021)?.pop().ok_or(Error::Date("empty".into()))?;
    assert_eq!(last.date, date(2021, 12, 31));
    assert_eq!(last.key, "new_years_day");
    assert_eq!(last.observed_from, Some(date(2022, 1, 1)));
    assert!(us.holidays(2022)?.iter().all(|holiday| holiday.key != "new_years_day"));

    Ok(())
}

#[test]
fn uk_substitute_days_skip_days_already_taken() -> TestResult {
    let england = Calendar::new(Country::UnitedKingdom).with_region("ENG")?;

    // 2022: Christmas on Sunday, Boxing Day on Monday, so the substitute is Tuesday 27 December.
    assert_eq!(keys_on(england, date(2022, 12, 26))?, ["boxing_day"]);
    assert_eq!(keys_on(england, date(2022, 12, 27))?, ["christmas_day"]);

    // 2027: Christmas on Saturday and Boxing Day on Sunday become Monday and Tuesday.
    assert_eq!(keys_on(england, date(2027, 12, 27))?, ["christmas_day"]);
    assert_eq!(keys_on(england, date(2027, 12, 28))?, ["boxing_day"]);

    // Scotland 2027: 1 January is a Friday, 2 January (Saturday) moves to Monday 4 January.
    let scotland = Calendar::new(Country::UnitedKingdom).with_region("GB-SCT")?;
    assert_eq!(keys_on(scotland, date(2027, 1, 4))?, ["second_january"]);

    Ok(())
}

#[test]
fn uk_regions_differ_and_national_calendar_holds_only_shared_days() -> TestResult {
    let uk = Calendar::new(Country::UnitedKingdom);
    let scotland = uk.with_region("scotland")?;
    let northern_ireland = uk.with_region("NI")?;

    assert!(!uk.is_holiday(date(2026, 4, 6))?);
    assert!(!scotland.is_holiday(date(2026, 4, 6))?);
    assert!(uk.with_region("WLS")?.is_holiday(date(2026, 4, 6))?);
    assert!(northern_ireland.is_holiday(date(2026, 7, 13))?);
    assert!(scotland.is_holiday(date(2026, 8, 3))?);
    assert!(!scotland.is_holiday(date(2026, 8, 31))?);

    Ok(())
}

#[test]
fn japan_adds_substitute_and_citizens_holidays() -> TestResult {
    let japan = Calendar::new(Country::Japan);

    let substitute = japan.holiday(date(2026, 5, 6))?.ok_or(Error::Date("missing".into()))?;
    assert_eq!(substitute.local_name, "振替休日");
    assert_eq!(substitute.observed_from, Some(date(2026, 5, 3)));

    assert_eq!(keys_on(japan, date(2026, 9, 22))?, ["citizens_holiday"]);
    assert_eq!(keys_on(japan, date(2025, 2, 24))?, ["substitute_holiday"]);

    Ok(())
}

#[test]
fn turkiye_feasts_come_from_the_diyanet_table() -> TestResult {
    let turkiye = Calendar::new(Country::Turkiye);

    assert_eq!(DIYANET.years, 2020..=2035);
    assert_eq!(DIYANET.first_days(IslamicFeast::EidAlFitr).count(), 17);

    // 2033 has two Ramazan Bayramı, and the first one's eve is New Year's Day.
    let holidays = turkiye.holidays(2033)?;
    let firsts: Vec<Date> = holidays
        .iter()
        .filter(|holiday| holiday.key == "ramazan_bayrami_1")
        .map(|holiday| holiday.date)
        .collect();
    assert_eq!(firsts, [date(2033, 1, 2), date(2033, 12, 23)]);
    assert_eq!(
        keys_on(turkiye, date(2033, 1, 1))?,
        ["new_years_day", "ramazan_bayrami_arife"]
    );

    Ok(())
}

#[test]
fn turkiye_outside_the_table_is_an_error() {
    let turkiye = Calendar::new(Country::Turkiye);

    for year in [2019, 2036] {
        assert_eq!(
            turkiye.holidays(year),
            Err(Error::YearOutOfRange {
                country: "TR",
                year,
                min: 2020,
                max: 2035,
            })
        );
    }

    assert!(turkiye.is_holiday(date(2036, 1, 1)).is_err());
    assert_eq!(Country::Turkiye.supported_years(), 2020..=2035);
}

#[test]
fn turkish_half_days_are_business_days_and_feasts_are_not() -> TestResult {
    let turkiye = Calendar::new(Country::Turkiye);

    let eve = turkiye.holidays_on(date(2026, 10, 28))?;
    assert_eq!(eve[0].kind, HolidayKind::HalfDay);
    assert_eq!(eve[0].local_name, "Cumhuriyet Bayramı Arifesi");
    assert!(!turkiye.is_holiday(date(2026, 10, 28))?);
    assert!(turkiye.is_business_day(date(2026, 10, 28))?);
    assert!(!turkiye.is_business_day(date(2026, 10, 29))?);
    assert!(!turkiye.is_business_day(date(2026, 5, 27))?);

    Ok(())
}

#[test]
fn every_country_computes_its_supported_range_edges() -> TestResult {
    for country in Country::ALL {
        let years = country.supported_years();

        for year in [*years.start(), 2025, 2026, *years.end()] {
            let holidays = country.holidays(year)?;
            assert!(!holidays.is_empty(), "{country} {year}");
            assert!(holidays.iter().all(|holiday| holiday.date.year() == year));
            assert!(holidays.windows(2).all(|pair| pair[0].date <= pair[1].date));
        }
    }

    assert_eq!(Country::ALL.len(), 26);

    Ok(())
}

#[test]
fn countries_and_regions_are_found_by_code() -> TestResult {
    assert_eq!(Country::from_code("tr")?, Country::Turkiye);
    assert_eq!("UK".parse::<Country>()?, Country::UnitedKingdom);
    assert_eq!(Country::Germany.code(), "DE");
    assert_eq!(Country::Germany.local_name(), "Deutschland");
    assert_eq!(Country::Germany.regions().len(), 16);
    assert_eq!(Country::Germany.region("de-by")?.name, "Bavaria");
    assert_eq!(Country::from_code("XX"), Err(Error::UnknownCountry("XX".into())));
    assert_eq!(
        Calendar::new(Country::Germany).with_region("ZZ"),
        Err(Error::UnknownRegion {
            country: "DE",
            region: "ZZ".into(),
        })
    );

    Ok(())
}

#[test]
fn local_names_follow_the_country_language() -> TestResult {
    let republic_day = Calendar::new(Country::Turkiye)
        .holiday(date(2026, 10, 29))?
        .ok_or(Error::Date("missing".into()))?;

    assert_eq!(republic_day.name, "Republic Day");
    assert_eq!(
        republic_day.name_in("tr", Country::Turkiye.language()),
        "Cumhuriyet Bayramı"
    );
    assert_eq!(republic_day.name_in("de", Country::Turkiye.language()), "Republic Day");

    Ok(())
}

#[test]
fn next_holiday_and_between() -> TestResult {
    let next = laravel_holidays::next_holiday(Country::Turkiye, date(2026, 10, 28))?;
    assert_eq!(next.map(|holiday| holiday.date), Some(date(2026, 10, 29)));

    // Across the year boundary.
    let next = laravel_holidays::next_holiday(Country::Germany, date(2025, 12, 26))?;
    assert_eq!(next.map(|holiday| holiday.date), Some(date(2026, 1, 1)));

    // Nothing after the last supported day.
    assert_eq!(
        laravel_holidays::next_holiday(Country::Turkiye, date(2035, 12, 31))?,
        None
    );

    let december = laravel_holidays::between(Country::Germany, date(2025, 12, 1), date(2026, 1, 1))?;
    let dates: Vec<Date> = december.iter().map(|holiday| holiday.date).collect();
    assert_eq!(dates, [date(2025, 12, 25), date(2025, 12, 26), date(2026, 1, 1)]);
    assert!(laravel_holidays::between(Country::Germany, date(2026, 1, 2), date(2026, 1, 1))?.is_empty());

    assert!(laravel_holidays::is_holiday(Country::Italy, date(2026, 10, 4))?);
    assert!(!laravel_holidays::is_holiday(Country::Italy, date(2025, 10, 4))?);
    assert_eq!(laravel_holidays::holidays(Country::India, 2026)?.len(), 3);

    Ok(())
}

#[test]
fn business_days_skip_weekends_and_holidays() -> TestResult {
    let germany = Calendar::new(Country::Germany);

    // Wednesday 24 December 2025 + 1 business day skips Christmas, St Stephen's and the weekend.
    assert_eq!(germany.add_business_days(date(2025, 12, 24), 1)?, date(2025, 12, 29));
    assert_eq!(germany.add_business_days(date(2025, 12, 29), -1)?, date(2025, 12, 24));
    assert_eq!(germany.add_business_days(date(2025, 12, 27), 0)?, date(2025, 12, 27));
    assert_eq!(germany.next_business_day(date(2025, 12, 31))?, date(2026, 1, 2));

    // December 2025 in Germany: 23 weekdays minus Christmas Day and St Stephen's Day.
    assert_eq!(germany.business_days_between(date(2025, 12, 1), date(2026, 1, 1))?, 21);
    assert_eq!(germany.business_days_between(date(2026, 1, 1), date(2025, 12, 1))?, -21);
    assert_eq!(germany.business_days_between(date(2025, 12, 1), date(2025, 12, 1))?, 0);

    // A Bavarian calendar also skips Epiphany.
    let bavaria = germany.with_region("BY")?;
    assert_eq!(bavaria.add_business_days(date(2026, 1, 5), 1)?, date(2026, 1, 7));

    Ok(())
}

#[test]
fn business_days_respect_a_custom_weekend() -> TestResult {
    let weekend: Weekend = "fri,sat".parse()?;
    let calendar = Calendar::new(Country::Turkiye).with_weekend(weekend);

    assert_eq!(calendar.weekend().days(), [Weekday::Friday, Weekday::Saturday]);
    assert!(calendar.is_business_day(date(2026, 1, 4))?); // Sunday
    assert!(!calendar.is_business_day(date(2026, 1, 2))?); // Friday
    assert_eq!(calendar.add_business_days(date(2026, 1, 1), 1)?, date(2026, 1, 4));

    assert_eq!("Saturday Sunday".parse::<Weekend>()?, Weekend::SATURDAY_SUNDAY);
    assert_eq!("none".parse::<Weekend>()?, Weekend::NONE);
    assert!("mon,tue,wed,thu,fri,sat,sun".parse::<Weekend>().is_err());
    assert!("someday".parse::<Weekend>().is_err());

    Ok(())
}

#[test]
fn business_days_fail_outside_the_supported_years() {
    let turkiye = Calendar::new(Country::Turkiye);

    assert!(turkiye.add_business_days(date(2035, 12, 28), 10).is_err());
}

#[cfg(feature = "serde")]
#[test]
fn holidays_serialize_to_json() -> TestResult {
    let holiday = Calendar::new(Country::UnitedStates)
        .holiday(date(2026, 7, 3))?
        .ok_or(Error::Date("missing".into()))?;
    let json = serde_json::to_value(&holiday).map_err(|error| Error::Date(error.to_string()))?;

    assert_eq!(json["date"], "2026-07-03");
    assert_eq!(json["key"], "independence_day");
    assert_eq!(json["kind"], "public");
    assert_eq!(json["observed_from"], "2026-07-04");
    assert_eq!(serde_json::json!(Country::Turkiye), "TR");

    Ok(())
}
