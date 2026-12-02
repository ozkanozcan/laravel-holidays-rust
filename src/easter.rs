//! Easter computus for the Western (Gregorian) and Orthodox (Julian) churches.

use jiff::civil::Date;

use crate::error::Result;
use crate::rules::add_days;

/// Western Easter Sunday, with the anonymous Gregorian algorithm (Meeus/Jones/Butcher).
///
/// Valid for every Gregorian year (1583 onwards).
///
/// ```
/// use jiff::civil::date;
///
/// assert_eq!(laravel_holidays::easter(2025)?, date(2025, 4, 20));
/// assert_eq!(laravel_holidays::easter(2026)?, date(2026, 4, 5));
/// # Ok::<(), laravel_holidays::Error>(())
/// ```
///
/// # Errors
///
/// Fails only for years jiff cannot represent.
pub fn easter(year: i16) -> Result<Date> {
    let y = i32::from(year);
    let a = y % 19;
    let b = y / 100;
    let c = y % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;

    date_from(year, month, day)
}

/// Orthodox Easter Sunday as a Gregorian date (Meeus' Julian algorithm, then the Julian to
/// Gregorian offset for the century).
///
/// ```
/// use jiff::civil::date;
///
/// assert_eq!(laravel_holidays::orthodox_easter(2025)?, date(2025, 4, 20));
/// assert_eq!(laravel_holidays::orthodox_easter(2026)?, date(2026, 4, 12));
/// # Ok::<(), laravel_holidays::Error>(())
/// ```
///
/// # Errors
///
/// Fails only for years jiff cannot represent.
pub fn orthodox_easter(year: i16) -> Result<Date> {
    let y = i32::from(year);
    let a = y % 4;
    let b = y % 7;
    let c = y % 19;
    let d = (19 * c + 15) % 30;
    let e = (2 * a + 4 * b - d + 34) % 7;
    let month = (d + e + 114) / 31;
    let day = (d + e + 114) % 31 + 1;
    // Days between the Julian and the Gregorian calendar in this century.
    let offset = y / 100 - y / 400 - 2;

    add_days(date_from(year, month, 1)?, i64::from(day - 1 + offset))
}

fn date_from(year: i16, month: i32, day: i32) -> Result<Date> {
    let month = i8::try_from(month).map_err(|_| crate::Error::Date(format!("month {month}")))?;
    let day = i8::try_from(day).map_err(|_| crate::Error::Date(format!("day {day}")))?;

    Ok(Date::new(year, month, day)?)
}
