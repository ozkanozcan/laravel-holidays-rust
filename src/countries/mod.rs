//! One module per country. Each defines a `DEFINITION` built from [`Rule`](crate::rules::Rule)s.

pub(crate) mod at;
pub(crate) mod au;
pub(crate) mod be;
pub(crate) mod br;
pub(crate) mod ca;
pub(crate) mod ch;
pub(crate) mod cz;
pub(crate) mod de;
pub(crate) mod dk;
pub(crate) mod es;
pub(crate) mod fi;
pub(crate) mod fr;
pub(crate) mod gb;
pub(crate) mod gr;
pub(crate) mod ie;
pub(crate) mod r#in;
pub(crate) mod it;
pub(crate) mod jp;
pub(crate) mod mx;
pub(crate) mod nl;
pub(crate) mod no;
pub(crate) mod pl;
pub(crate) mod pt;
pub(crate) mod se;
pub(crate) mod tr;
pub(crate) mod us;

/// What every country module imports.
pub(crate) mod prelude {
    pub(crate) use jiff::civil::Date;
    pub(crate) use jiff::civil::Weekday::{Friday, Monday, Saturday, Thursday, Wednesday};

    pub(crate) use crate::calendar::Weekend;
    pub(crate) use crate::country::{Definition, MAX_YEAR, MIN_YEAR, Region};
    pub(crate) use crate::error::Result;
    pub(crate) use crate::rules::Observe::{NearestWeekday, Substitute};
    pub(crate) use crate::rules::When::{Custom, Dates, Easter, Fixed, Islamic, Nth, OnOrAfter, Orthodox};
    pub(crate) use crate::rules::{Rule, on_or_after};

    pub(crate) use super::national;
}

use prelude::*;

/// A country with a Saturday-Sunday weekend, no regions and the default year range.
pub(crate) const fn national(
    code: &'static str,
    name: &'static str,
    local_name: &'static str,
    language: &'static str,
    rules: &'static [Rule],
) -> Definition {
    Definition {
        code,
        name,
        local_name,
        language,
        weekend: Weekend::SATURDAY_SUNDAY,
        regions: &[],
        rules,
        post: None,
        years: MIN_YEAR..=MAX_YEAR,
    }
}
