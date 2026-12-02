//! Helpers shared by the integration tests.

use laravel_holidays::{Calendar, Country, HolidayKind};

/// Renders a calendar year as one line per holiday: `date name [kind] (for original date)`.
pub fn render(country: Country, region: Option<&str>, year: i16) -> String {
    let mut calendar = Calendar::new(country);

    if let Some(region) = region {
        calendar = calendar.with_region(region).unwrap_or_else(|error| panic!("{error}"));
    }

    calendar
        .holidays(year)
        .unwrap_or_else(|error| panic!("{error}"))
        .iter()
        .map(|holiday| {
            let kind = match holiday.kind {
                HolidayKind::Public => "",
                HolidayKind::Bank => " [bank]",
                HolidayKind::Observance => " [observance]",
                HolidayKind::HalfDay => " [half day]",
            };
            let observed = holiday
                .observed_from
                .map(|date| format!(" (for {date})"))
                .unwrap_or_default();

            format!("{} {}{kind}{observed}", holiday.date, holiday.name)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Asserts the complete list of a year, written as indented lines.
#[track_caller]
pub fn assert_holidays(country: Country, region: Option<&str>, year: i16, expected: &str) {
    let expected = expected
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n");

    assert_eq!(render(country, region, year), expected, "{country} {region:?} {year}");
}
