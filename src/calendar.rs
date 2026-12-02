//! [`Calendar`]: holidays and business days of one country (and region), with its weekend.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::str::FromStr;

use jiff::civil::{Date, Weekday};

use crate::country::{Country, Region};
use crate::error::{Error, Result};
use crate::holiday::Holiday;
use crate::rules::{add_days, evaluate};

/// The days of the week that are not working days.
///
/// ```
/// use jiff::civil::Weekday;
/// use laravel_holidays::Weekend;
///
/// let weekend: Weekend = "fri,sat".parse()?;
///
/// assert_eq!(weekend, Weekend::FRIDAY_SATURDAY);
/// assert!(weekend.contains(Weekday::Friday));
/// assert!(!weekend.contains(Weekday::Sunday));
/// # Ok::<(), laravel_holidays::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Weekend(u8);

const DAYS: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

impl Weekend {
    /// Saturday and Sunday, the weekend of every country this crate ships.
    pub const SATURDAY_SUNDAY: Self = Self::of(&[Weekday::Saturday, Weekday::Sunday]);
    /// Friday and Saturday, as in much of the Middle East.
    pub const FRIDAY_SATURDAY: Self = Self::of(&[Weekday::Friday, Weekday::Saturday]);
    /// Only Sunday.
    pub const SUNDAY: Self = Self::of(&[Weekday::Sunday]);
    /// No weekend: every day that is not a holiday is a business day.
    pub const NONE: Self = Self(0);

    /// A weekend made of `days`.
    #[must_use]
    pub const fn of(days: &[Weekday]) -> Self {
        let mut bits = 0;
        let mut index = 0;

        while index < days.len() {
            bits |= 1 << days[index].to_monday_zero_offset();
            index += 1;
        }

        Self(bits)
    }

    /// Whether `day` is part of the weekend.
    #[must_use]
    pub const fn contains(self, day: Weekday) -> bool {
        self.0 & (1 << day.to_monday_zero_offset()) != 0
    }

    /// The weekend days, Monday first.
    #[must_use]
    pub fn days(self) -> Vec<Weekday> {
        DAYS.into_iter().filter(|day| self.contains(*day)).collect()
    }

    const fn is_every_day(self) -> bool {
        self.0 == 0b111_1111
    }
}

impl fmt::Debug for Weekend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Weekend").field(&self.days()).finish()
    }
}

impl FromStr for Weekend {
    type Err = Error;

    /// Parses day names or three-letter abbreviations separated by commas, spaces or `-`:
    /// `"sat,sun"`, `"Friday Saturday"`. `"none"` or an empty string is no weekend.
    fn from_str(text: &str) -> Result<Self> {
        let mut days = Vec::new();

        for word in text
            .split([',', ' ', '-', ';'])
            .map(str::trim)
            .filter(|word| !word.is_empty())
        {
            if word.eq_ignore_ascii_case("none") {
                continue;
            }

            let day = DAYS
                .into_iter()
                .find(|day| {
                    let name = format!("{day:?}");
                    word.eq_ignore_ascii_case(&name) || word.eq_ignore_ascii_case(&name[..3])
                })
                .ok_or_else(|| Error::InvalidWeekend(text.to_owned()))?;

            days.push(day);
        }

        let weekend = Self::of(&days);

        if weekend.is_every_day() {
            return Err(Error::InvalidWeekend(text.to_owned()));
        }

        Ok(weekend)
    }
}

/// Holidays and business days of one country, optionally narrowed to a region.
///
/// Without a region a calendar holds only the holidays observed in the whole country. With a
/// region it adds that region's holidays.
///
/// ```
/// use jiff::civil::date;
/// use laravel_holidays::{Calendar, Country};
///
/// let scotland = Calendar::new(Country::UnitedKingdom).with_region("SCT")?;
///
/// assert!(scotland.is_holiday(date(2026, 1, 2))?);
/// assert_eq!(scotland.add_business_days(date(2026, 12, 24), 1)?, date(2026, 12, 29));
/// # Ok::<(), laravel_holidays::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Calendar {
    country: Country,
    region: Option<&'static Region>,
    weekend: Weekend,
}

impl Calendar {
    /// The national calendar of `country`, with the country's usual weekend.
    #[must_use]
    pub fn new(country: Country) -> Self {
        Self {
            country,
            region: None,
            weekend: country.weekend(),
        }
    }

    /// The national calendar of the country with ISO code `code`.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownCountry`] for an unsupported code.
    pub fn for_code(code: &str) -> Result<Self> {
        Ok(Self::new(Country::from_code(code)?))
    }

    /// Narrows the calendar to a region, such as `BY` (or `DE-BY`) for Bavaria.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownRegion`] when the country has no such region.
    pub fn with_region(mut self, code: &str) -> Result<Self> {
        self.region = Some(self.country.region(code)?);
        Ok(self)
    }

    /// Replaces the weekend, for organisations that do not follow the country's usual weekend.
    #[must_use]
    pub fn with_weekend(mut self, weekend: Weekend) -> Self {
        self.weekend = weekend;
        self
    }

    /// The country.
    #[must_use]
    pub fn country(&self) -> Country {
        self.country
    }

    /// The region, when the calendar is narrowed to one.
    #[must_use]
    pub fn region(&self) -> Option<&'static Region> {
        self.region
    }

    /// The weekend days.
    #[must_use]
    pub fn weekend(&self) -> Weekend {
        self.weekend
    }

    /// Every holiday in `year`, in date order. Observed and substitute days are listed on the day
    /// off, with [`Holiday::observed_from`] set.
    ///
    /// # Errors
    ///
    /// [`Error::YearOutOfRange`] outside [`Country::supported_years`].
    pub fn holidays(&self, year: i16) -> Result<Vec<Holiday>> {
        let definition = self.country.definition();

        if !definition.years.contains(&year) {
            return Err(Error::YearOutOfRange {
                country: definition.code,
                year,
                min: *definition.years.start(),
                max: *definition.years.end(),
            });
        }

        let region = self.region.map(|region| region.code);
        let mut holidays = Vec::new();

        // Observed days can cross the year boundary (US New Year's Day on 31 December).
        for base in [year - 1, year, year + 1] {
            holidays.extend(
                evaluate(definition.rules, definition.post, region, base)?
                    .into_iter()
                    .filter(|holiday| holiday.date.year() == year),
            );
        }

        holidays.sort_by_key(|holiday| holiday.date);
        let mut seen = HashSet::new();
        holidays.retain(|holiday| seen.insert((holiday.date, holiday.key)));

        Ok(holidays)
    }

    /// Every holiday on `date` (usually none or one), of any kind.
    ///
    /// # Errors
    ///
    /// [`Error::YearOutOfRange`] outside [`Country::supported_years`].
    pub fn holidays_on(&self, date: Date) -> Result<Vec<Holiday>> {
        Ok(self
            .holidays(date.year())?
            .into_iter()
            .filter(|holiday| holiday.date == date)
            .collect())
    }

    /// The holiday on `date` that makes it a day off, if any (a public or bank holiday).
    ///
    /// # Errors
    ///
    /// [`Error::YearOutOfRange`] outside [`Country::supported_years`].
    pub fn holiday(&self, date: Date) -> Result<Option<Holiday>> {
        Ok(self
            .holidays_on(date)?
            .into_iter()
            .find(|holiday| holiday.kind.is_day_off()))
    }

    /// Whether `date` is a public or bank holiday. Half days and observances are not.
    ///
    /// # Errors
    ///
    /// [`Error::YearOutOfRange`] outside [`Country::supported_years`].
    pub fn is_holiday(&self, date: Date) -> Result<bool> {
        Ok(self.holiday(date)?.is_some())
    }

    /// The first public or bank holiday after `date` (not on it).
    ///
    /// Returns `None` when the next holiday would be beyond the supported years.
    ///
    /// # Errors
    ///
    /// [`Error::YearOutOfRange`] when `date` itself is outside [`Country::supported_years`].
    pub fn next_holiday(&self, date: Date) -> Result<Option<Holiday>> {
        let years = self.country.supported_years();

        for year in date.year()..=date.year().saturating_add(1) {
            if year != date.year() && !years.contains(&year) {
                break;
            }

            let next = self
                .holidays(year)?
                .into_iter()
                .find(|holiday| holiday.date > date && holiday.kind.is_day_off());

            if next.is_some() {
                return Ok(next);
            }
        }

        Ok(None)
    }

    /// Every holiday, of any kind, from `from` to `to`, both included, in date order.
    ///
    /// # Errors
    ///
    /// [`Error::YearOutOfRange`] when the range reaches outside [`Country::supported_years`].
    pub fn between(&self, from: Date, to: Date) -> Result<Vec<Holiday>> {
        let mut holidays = Vec::new();

        if from > to {
            return Ok(holidays);
        }

        for year in from.year()..=to.year() {
            holidays.extend(
                self.holidays(year)?
                    .into_iter()
                    .filter(|holiday| holiday.date >= from && holiday.date <= to),
            );
        }

        Ok(holidays)
    }

    /// Whether `date` falls on the calendar's weekend.
    #[must_use]
    pub fn is_weekend(&self, date: Date) -> bool {
        self.weekend.contains(date.weekday())
    }

    /// Whether `date` is a working day: not on the weekend and not a public or bank holiday.
    /// A half day ([`HolidayKind::HalfDay`](crate::HolidayKind::HalfDay)) is a business day.
    ///
    /// # Errors
    ///
    /// [`Error::YearOutOfRange`] outside [`Country::supported_years`].
    pub fn is_business_day(&self, date: Date) -> Result<bool> {
        DaysOff::new(self).is_business_day(date)
    }

    /// The first business day after `date`.
    ///
    /// # Errors
    ///
    /// [`Error::YearOutOfRange`] when the search leaves the supported years.
    pub fn next_business_day(&self, date: Date) -> Result<Date> {
        self.add_business_days(date, 1)
    }

    /// Moves `days` business days from `date`: forwards when positive, backwards when negative.
    /// `date` itself is never counted, so adding 1 to a Friday gives the next Monday (on a
    /// Saturday-Sunday weekend with no holiday). Adding 0 returns `date` unchanged.
    ///
    /// # Errors
    ///
    /// [`Error::YearOutOfRange`] when the result leaves the supported years, and
    /// [`Error::InvalidWeekend`] when every day of the week is a weekend day.
    pub fn add_business_days(&self, date: Date, days: i32) -> Result<Date> {
        self.ensure_working_week()?;

        let mut index = DaysOff::new(self);
        let step = if days < 0 { -1 } else { 1 };
        let mut remaining = days.unsigned_abs();
        let mut current = date;

        while remaining > 0 {
            current = add_days(current, step)?;

            if index.is_business_day(current)? {
                remaining -= 1;
            }
        }

        Ok(current)
    }

    /// Counts the business days from `from` (included) to `to` (excluded). The result is negative
    /// when `to` is before `from`, so `add_business_days(from, n)` and this count agree.
    ///
    /// # Errors
    ///
    /// [`Error::YearOutOfRange`] when the range leaves the supported years.
    pub fn business_days_between(&self, from: Date, to: Date) -> Result<i64> {
        let (start, end, sign) = if from <= to { (from, to, 1) } else { (to, from, -1) };
        let mut index = DaysOff::new(self);
        let mut count = 0;
        let mut current = start;

        while current < end {
            if index.is_business_day(current)? {
                count += 1;
            }

            current = add_days(current, 1)?;
        }

        Ok(sign * count)
    }

    fn ensure_working_week(&self) -> Result<()> {
        if self.weekend.is_every_day() {
            return Err(Error::InvalidWeekend(format!("{:?}", self.weekend)));
        }

        Ok(())
    }
}

/// Days off per year, computed once per year for business-day loops.
struct DaysOff<'a> {
    calendar: &'a Calendar,
    years: HashMap<i16, HashSet<Date>>,
}

impl<'a> DaysOff<'a> {
    fn new(calendar: &'a Calendar) -> Self {
        Self {
            calendar,
            years: HashMap::new(),
        }
    }

    fn is_business_day(&mut self, date: Date) -> Result<bool> {
        if self.calendar.is_weekend(date) {
            return Ok(false);
        }

        let year = date.year();

        if !self.years.contains_key(&year) {
            let days = self
                .calendar
                .holidays(year)?
                .into_iter()
                .filter(|holiday| holiday.kind.is_day_off())
                .map(|holiday| holiday.date)
                .collect();
            self.years.insert(year, days);
        }

        Ok(!self.years.get(&year).is_some_and(|days| days.contains(&date)))
    }
}
