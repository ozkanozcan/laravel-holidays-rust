//! Public holidays and business days for [Laravel Rust](https://laravel.com/rust).
//!
//! Holidays are computed from rules (fixed dates, nth weekdays, Easter offsets, weekend
//! observance and substitute days), not copied from data files. The only embedded dates are the
//! Islamic feasts Türkiye observes, taken from the table the Presidency of Religious Affairs
//! (Diyanet) publishes, for 2020 to 2035.
//!
//! The crate has two layers:
//!
//! - The **core** ([`Calendar`], [`Country`], [`Holiday`], [`Weekend`], [`Error`]) does not
//!   depend on any framework and compiles with `--no-default-features`.
//! - The **`laravel` feature** (on by default) adds the integration in [`integration`]: a config
//!   section, the [`HolidaysServiceProvider`], the [`BusinessDay`](integration::BusinessDay)
//!   validation rule and the `holidays:list` command. The `minijinja` feature adds template
//!   functions.
//!
//! ```
//! use jiff::civil::date;
//! use laravel_holidays::{Calendar, Country, HolidayKind};
//!
//! let turkiye = Calendar::new(Country::Turkiye);
//! let holidays = turkiye.holidays(2026)?;
//!
//! assert_eq!(holidays[0].local_name, "Yılbaşı");
//! assert!(turkiye.is_holiday(date(2026, 3, 20))?); // Ramazan Bayramı
//! assert_eq!(turkiye.holidays_on(date(2026, 10, 28))?[0].kind, HolidayKind::HalfDay);
//! assert_eq!(turkiye.add_business_days(date(2026, 3, 18), 2)?, date(2026, 3, 23));
//! # Ok::<(), laravel_holidays::Error>(())
//! ```

mod calendar;
mod countries;
mod country;
mod easter;
mod error;
mod holiday;
pub mod islamic;
mod rules;

#[cfg(feature = "laravel")]
pub mod integration;

pub use calendar::{Calendar, Weekend};
pub use country::{Country, MAX_YEAR, MIN_YEAR, Region};
pub use easter::{easter, orthodox_easter};
pub use error::{Error, Result};
pub use holiday::{Holiday, HolidayKind};
/// The date library this crate uses, re-exported so callers use the same version.
pub use jiff;

#[cfg(feature = "laravel")]
pub use integration::{BusinessDay, BusinessDayIn, HolidaysConfig, HolidaysServiceProvider};

use jiff::civil::Date;

/// The national holidays of `country` in `year` (spatie/holidays' `Holidays::for($country)->get()`).
///
/// # Errors
///
/// [`Error::YearOutOfRange`] outside [`Country::supported_years`].
pub fn holidays(country: Country, year: i16) -> Result<Vec<Holiday>> {
    Calendar::new(country).holidays(year)
}

/// Whether `date` is a national public or bank holiday in `country`.
///
/// # Errors
///
/// [`Error::YearOutOfRange`] outside [`Country::supported_years`].
pub fn is_holiday(country: Country, date: Date) -> Result<bool> {
    Calendar::new(country).is_holiday(date)
}

/// The first national public or bank holiday in `country` after `date`.
///
/// # Errors
///
/// [`Error::YearOutOfRange`] when `date` is outside [`Country::supported_years`].
pub fn next_holiday(country: Country, date: Date) -> Result<Option<Holiday>> {
    Calendar::new(country).next_holiday(date)
}

/// Every national holiday in `country` from `from` to `to`, both included.
///
/// # Errors
///
/// [`Error::YearOutOfRange`] when the range leaves [`Country::supported_years`].
pub fn between(country: Country, from: Date, to: Date) -> Result<Vec<Holiday>> {
    Calendar::new(country).between(from, to)
}
