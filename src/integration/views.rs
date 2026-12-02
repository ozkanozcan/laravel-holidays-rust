//! MiniJinja template functions, behind the `minijinja` feature.
//!
//! The [`HolidaysServiceProvider`](crate::HolidaysServiceProvider) registers them with the
//! configured calendar:
//!
//! ```html
//! {% if is_holiday(order.ships_on) %}Ships after the holiday{% endif %}
//! {{ holiday_name("2026-10-29") }}          {# Republic Day #}
//! {{ holiday_name("2026-10-29", "tr") }}    {# Cumhuriyet Bayramı #}
//! {% if not is_business_day(delivery.date) %}Next business day{% endif %}
//! ```
//!
//! Each function takes a `YYYY-MM-DD` date or an ISO timestamp. `holiday_name` returns `none` when
//! the date is not a public or bank holiday.

use ::laravel::view::minijinja::{Environment, Error, ErrorKind};
use jiff::civil::Date;

use crate::calendar::Calendar;

/// Registers `is_holiday`, `is_business_day` and `holiday_name` for `calendar`.
pub fn register(environment: &mut Environment<'static>, calendar: Calendar) {
    environment.add_function("is_holiday", move |date: String| -> Result<bool, Error> {
        calendar.is_holiday(parse(&date)?).map_err(failed)
    });

    environment.add_function("is_business_day", move |date: String| -> Result<bool, Error> {
        calendar.is_business_day(parse(&date)?).map_err(failed)
    });

    environment.add_function(
        "holiday_name",
        move |date: String, language: Option<String>| -> Result<Option<String>, Error> {
            let holiday = calendar.holiday(parse(&date)?).map_err(failed)?;

            Ok(holiday.map(|holiday| match language {
                Some(language) => holiday.name_in(&language, calendar.country().language()).to_owned(),
                None => holiday.name.to_owned(),
            }))
        },
    );
}

fn parse(text: &str) -> Result<Date, Error> {
    let text = text.trim();

    text.get(..10)
        .and_then(|day| day.parse::<Date>().ok())
        .ok_or_else(|| Error::new(ErrorKind::InvalidOperation, format!("[{text}] is not a date")))
}

fn failed(error: crate::Error) -> Error {
    Error::new(ErrorKind::InvalidOperation, error.to_string())
}
