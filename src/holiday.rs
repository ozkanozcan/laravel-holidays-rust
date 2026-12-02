//! The [`Holiday`] value and its [`HolidayKind`].

use std::fmt;

use jiff::civil::Date;

/// What a holiday means for work and banking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum HolidayKind {
    /// A statutory public holiday: a day off by law.
    Public,
    /// Not a statutory holiday, but banks and most offices close (bank holidays, de facto days off).
    Bank,
    /// A day that is marked in the calendar but is a normal working day.
    Observance,
    /// Half a working day, such as the afternoon of a Turkish *arife*.
    HalfDay,
}

impl HolidayKind {
    /// Whether the whole day is off, so it is not a business day.
    ///
    /// [`Public`](Self::Public) and [`Bank`](Self::Bank) holidays are days off;
    /// [`Observance`](Self::Observance) and [`HalfDay`](Self::HalfDay) are not.
    #[must_use]
    pub const fn is_day_off(self) -> bool {
        matches!(self, Self::Public | Self::Bank)
    }

    /// The snake_case name, as used in JSON.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Bank => "bank",
            Self::Observance => "observance",
            Self::HalfDay => "half_day",
        }
    }
}

impl fmt::Display for HolidayKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One holiday on one date.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Holiday {
    /// The date the holiday is on. For an observed or substitute day this is the day off.
    pub date: Date,
    /// A stable, language-independent identifier such as `christmas_day` or `ramazan_bayrami_1`.
    pub key: &'static str,
    /// The English name.
    pub name: &'static str,
    /// The name in the country's language ([`Country::language`](crate::Country::language)).
    pub local_name: &'static str,
    /// What the holiday means for work.
    pub kind: HolidayKind,
    /// For an observed or substitute day, the date the holiday itself fell on.
    pub observed_from: Option<Date>,
    /// Whether the holiday applies only to some regions of the country.
    pub regional: bool,
}

impl Holiday {
    /// The name in `language` (an ISO 639-1 code): the local name when it is the country's language,
    /// otherwise the English name.
    #[must_use]
    pub fn name_in(&self, language: &str, country_language: &str) -> &'static str {
        if language.eq_ignore_ascii_case(country_language) {
            self.local_name
        } else {
            self.name
        }
    }

    /// Whether this entry is an observed or substitute day for a holiday on another date.
    #[must_use]
    pub fn is_observed(&self) -> bool {
        self.observed_from.is_some()
    }
}

impl fmt::Display for Holiday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.date, self.name)
    }
}
