//! The rule engine: how a holiday's date is found for a year, and how weekend holidays move.

use std::collections::HashSet;

use jiff::Span;
use jiff::civil::{Date, Weekday};

use crate::easter::{easter, orthodox_easter};
use crate::error::Result;
use crate::holiday::{Holiday, HolidayKind};
use crate::islamic::{FeastTable, IslamicFeast};

/// A rule computed by a function, for one-off moves and rules that fit no other strategy.
pub(crate) type CustomFn = fn(i16) -> Result<Option<Date>>;

/// A country hook that runs after the rules, such as Japan's substitute and sandwiched days.
pub(crate) type PostFn = fn(&mut Vec<Holiday>, i16) -> Result<()>;

/// Where a holiday falls in a given year.
#[derive(Clone, Copy)]
pub(crate) enum When {
    /// The same month and day every year.
    Fixed(i8, i8),
    /// The nth weekday of a month; a negative `nth` counts from the end (`-1` is the last).
    Nth(i8, i8, Weekday),
    /// The first given weekday on or after a month and day.
    OnOrAfter(i8, i8, Weekday),
    /// Days relative to Western Easter Sunday.
    Easter(i16),
    /// Days relative to Orthodox Easter Sunday.
    Orthodox(i16),
    /// Days relative to the first day of an Islamic feast, from a published table.
    Islamic(&'static FeastTable, IslamicFeast, i16),
    /// A function of the year.
    Custom(CustomFn),
    /// One-off dates; only those in the year apply.
    Dates(&'static [Date]),
}

/// What happens when a holiday falls on a weekend.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Observe {
    /// Nothing: the holiday stays where it is.
    Never,
    /// Saturday moves to Friday and Sunday to Monday (US federal).
    NearestWeekday,
    /// The next weekday that is not already a holiday (UK substitute bank holidays).
    Substitute,
}

/// One holiday rule of a country.
#[derive(Clone, Copy)]
pub(crate) struct Rule {
    pub key: &'static str,
    pub name: &'static str,
    pub local_name: &'static str,
    pub kind: HolidayKind,
    pub when: When,
    pub observe: Observe,
    pub regions: &'static [&'static str],
    pub since: i16,
    pub until: i16,
}

impl Rule {
    pub const fn new(key: &'static str, name: &'static str, local_name: &'static str, when: When) -> Self {
        Self {
            key,
            name,
            local_name,
            kind: HolidayKind::Public,
            when,
            observe: Observe::Never,
            regions: &[],
            since: i16::MIN,
            until: i16::MAX,
        }
    }

    pub const fn bank(mut self) -> Self {
        self.kind = HolidayKind::Bank;
        self
    }

    pub const fn observance(mut self) -> Self {
        self.kind = HolidayKind::Observance;
        self
    }

    pub const fn half_day(mut self) -> Self {
        self.kind = HolidayKind::HalfDay;
        self
    }

    pub const fn observe(mut self, observe: Observe) -> Self {
        self.observe = observe;
        self
    }

    pub const fn regions(mut self, regions: &'static [&'static str]) -> Self {
        self.regions = regions;
        self
    }

    pub const fn since(mut self, year: i16) -> Self {
        self.since = year;
        self
    }

    pub const fn until(mut self, year: i16) -> Self {
        self.until = year;
        self
    }

    fn applies(&self, year: i16, region: Option<&str>) -> bool {
        (self.since..=self.until).contains(&year)
            && (self.regions.is_empty() || region.is_some_and(|region| self.regions.contains(&region)))
    }

    fn dates(&self, year: i16) -> Result<Vec<Date>> {
        Ok(match self.when {
            When::Fixed(month, day) => vec![Date::new(year, month, day)?],
            When::Nth(month, nth, weekday) => vec![Date::new(year, month, 1)?.nth_weekday_of_month(nth, weekday)?],
            When::OnOrAfter(month, day, weekday) => vec![on_or_after(Date::new(year, month, day)?, weekday)?],
            When::Easter(offset) => vec![add_days(easter(year)?, i64::from(offset))?],
            When::Orthodox(offset) => vec![add_days(orthodox_easter(year)?, i64::from(offset))?],
            When::Islamic(table, feast, offset) => table
                .first_days(feast)
                .map(|first| add_days(first, i64::from(offset)))
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .filter(|date| date.year() == year)
                .collect(),
            When::Custom(function) => function(year)?.into_iter().collect(),
            When::Dates(dates) => dates.iter().copied().filter(|date| date.year() == year).collect(),
        })
    }
}

/// `date` plus `days` days.
pub(crate) fn add_days(date: Date, days: i64) -> Result<Date> {
    Ok(date.checked_add(Span::new().try_days(days)?)?)
}

/// The first `weekday` on or after `date`.
pub(crate) fn on_or_after(date: Date, weekday: Weekday) -> Result<Date> {
    add_days(date, i64::from(weekday.since(date.weekday())))
}

pub(crate) fn is_saturday_or_sunday(date: Date) -> bool {
    matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday)
}

/// Every holiday the rules produce for `base`, after weekend observance, before filtering to a
/// calendar year (US New Year's Day can be observed on 31 December of the year before).
pub(crate) fn evaluate(rules: &[Rule], post: Option<PostFn>, region: Option<&str>, base: i16) -> Result<Vec<Holiday>> {
    let mut entries: Vec<(Holiday, Observe)> = Vec::new();

    for rule in rules.iter().filter(|rule| rule.applies(base, region)) {
        for date in rule.dates(base)? {
            entries.push((
                Holiday {
                    date,
                    key: rule.key,
                    name: rule.name,
                    local_name: rule.local_name,
                    kind: rule.kind,
                    observed_from: None,
                    regional: !rule.regions.is_empty(),
                },
                rule.observe,
            ));
        }
    }

    for (holiday, observe) in &mut entries {
        let shift = match (*observe, holiday.date.weekday()) {
            (Observe::NearestWeekday, Weekday::Saturday) => -1,
            (Observe::NearestWeekday, Weekday::Sunday) => 1,
            _ => 0,
        };

        if shift != 0 {
            holiday.observed_from = Some(holiday.date);
            holiday.date = add_days(holiday.date, shift)?;
        }
    }

    substitute(&mut entries)?;

    let mut holidays: Vec<Holiday> = entries.into_iter().map(|(holiday, _)| holiday).collect();
    holidays.sort_by_key(|holiday| holiday.date);

    if let Some(post) = post {
        post(&mut holidays, base)?;
        holidays.sort_by_key(|holiday| holiday.date);
    }

    Ok(holidays)
}

/// Moves weekend holidays with [`Observe::Substitute`] to the next weekday that is not already a
/// day off, in date order, so Christmas on Saturday and Boxing Day on Sunday become Monday and
/// Tuesday.
fn substitute(entries: &mut [(Holiday, Observe)]) -> Result<()> {
    let moves = |(holiday, observe): &(Holiday, Observe)| {
        *observe == Observe::Substitute && is_saturday_or_sunday(holiday.date)
    };

    let mut taken: HashSet<Date> = entries
        .iter()
        .filter(|entry| !moves(entry) && entry.0.kind.is_day_off())
        .map(|(holiday, _)| holiday.date)
        .collect();

    let mut pending: Vec<usize> = (0..entries.len()).filter(|&index| moves(&entries[index])).collect();
    pending.sort_by_key(|&index| entries[index].0.date);

    for index in pending {
        let holiday = &mut entries[index].0;
        let mut date = add_days(holiday.date, 1)?;

        while is_saturday_or_sunday(date) || taken.contains(&date) {
            date = add_days(date, 1)?;
        }

        taken.insert(date);
        holiday.observed_from = Some(holiday.date);
        holiday.date = date;
    }

    Ok(())
}
