//! Islamic (Hijri) feast dates as published tables, not astronomical calculation.
//!
//! The Islamic calendar is lunar and its months start with the sighting or the calculated
//! visibility of the new crescent, which each authority decides on its own. A computed
//! approximation can be a day off, so countries that need these feasts use the dates their
//! authority publishes, embedded here for a bounded range of years. Asking for a year outside the
//! range is an error ([`Error::YearOutOfRange`](crate::Error::YearOutOfRange)).

use std::ops::RangeInclusive;

use jiff::civil::Date;

/// An Islamic feast whose first day is taken from a published table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IslamicFeast {
    /// Eid al-Fitr (Ramazan Bayramı), 1 Shawwal.
    EidAlFitr,
    /// Eid al-Adha (Kurban Bayramı), 10 Dhu al-Hijjah.
    EidAlAdha,
}

/// A published table of feast first days.
#[derive(Debug, Clone)]
pub struct FeastTable {
    /// Who publishes the dates.
    pub source: &'static str,
    /// The Gregorian years the table covers completely.
    pub years: RangeInclusive<i16>,
    /// First day of each feast, in date order.
    pub dates: &'static [(IslamicFeast, Date)],
}

impl FeastTable {
    /// First days of `feast` in Gregorian `year` (Eid al-Fitr falls twice in 2033).
    pub fn first_days(&self, feast: IslamicFeast) -> impl Iterator<Item = Date> + '_ {
        self.dates
            .iter()
            .filter(move |(candidate, _)| *candidate == feast)
            .map(|(_, date)| *date)
    }
}

const fn d(year: i16, month: i8, day: i8) -> Date {
    Date::constant(year, month, day)
}

use IslamicFeast::{EidAlAdha as Adha, EidAlFitr as Fitr};

/// Türkiye: first days of Ramazan Bayramı and Kurban Bayramı as published by the Presidency of
/// Religious Affairs (Diyanet İşleri Başkanlığı).
///
/// 2022 to 2035 are taken from Diyanet's "Resmi Tatiller" pages
/// (<https://vakithesaplama.diyanet.gov.tr/>, one page per year). 2020 and 2021 are past dates as
/// observed in Türkiye.
pub const DIYANET: FeastTable = FeastTable {
    source: "Diyanet İşleri Başkanlığı (vakithesaplama.diyanet.gov.tr)",
    years: 2020..=2035,
    dates: &[
        (Fitr, d(2020, 5, 24)),
        (Adha, d(2020, 7, 31)),
        (Fitr, d(2021, 5, 13)),
        (Adha, d(2021, 7, 20)),
        (Fitr, d(2022, 5, 2)),
        (Adha, d(2022, 7, 9)),
        (Fitr, d(2023, 4, 21)),
        (Adha, d(2023, 6, 28)),
        (Fitr, d(2024, 4, 10)),
        (Adha, d(2024, 6, 16)),
        (Fitr, d(2025, 3, 30)),
        (Adha, d(2025, 6, 6)),
        (Fitr, d(2026, 3, 20)),
        (Adha, d(2026, 5, 27)),
        (Fitr, d(2027, 3, 9)),
        (Adha, d(2027, 5, 16)),
        (Fitr, d(2028, 2, 26)),
        (Adha, d(2028, 5, 5)),
        (Fitr, d(2029, 2, 14)),
        (Adha, d(2029, 4, 24)),
        (Fitr, d(2030, 2, 4)),
        (Adha, d(2030, 4, 13)),
        (Fitr, d(2031, 1, 24)),
        (Adha, d(2031, 4, 2)),
        (Fitr, d(2032, 1, 14)),
        (Adha, d(2032, 3, 22)),
        (Fitr, d(2033, 1, 2)),
        (Adha, d(2033, 3, 11)),
        (Fitr, d(2033, 12, 23)),
        (Adha, d(2034, 3, 1)),
        (Fitr, d(2034, 12, 12)),
        (Adha, d(2035, 2, 18)),
        (Fitr, d(2035, 12, 1)),
    ],
};
