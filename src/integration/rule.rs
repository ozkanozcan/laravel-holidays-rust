use ::laravel::context::Context;
use ::laravel::validation::{Field, InputValue, Message, RuleError, ValidationRule};
use jiff::civil::Date;

use crate::calendar::Calendar;

const NOT_A_DATE: &str = "The :attribute must be a valid date.";
const NOT_A_BUSINESS_DAY: &str = "The :attribute must be a business day.";

/// Validation rule: the field is a `YYYY-MM-DD` date that is a business day in the configured
/// calendar (not a weekend day, not a public or bank holiday).
///
/// The calendar is the [`Calendar`] singleton the
/// [`HolidaysServiceProvider`](crate::HolidaysServiceProvider) registers. Use [`BusinessDayIn`]
/// for another calendar.
///
/// ```ignore
/// #[laravel::input]
/// #[validate(anyone)]
/// pub struct StoreDelivery {
///     #[validate(required, today_or_after, BusinessDay)]
///     pub delivers_on: jiff::civil::Date,
/// }
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct BusinessDay;

impl BusinessDay {
    /// The rule for an explicit calendar instead of the configured one.
    #[must_use]
    pub fn of(calendar: Calendar) -> BusinessDayIn {
        BusinessDayIn(calendar)
    }
}

impl ValidationRule for BusinessDay {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(date) = date_of(field)? else {
            return Ok(());
        };

        if Context::current().is_none() {
            return Err(RuleError::Failed(::laravel::Error::msg(
                "The BusinessDay rule needs the application: validate inside a request, a command or Application::scope, or use BusinessDay::of(calendar).",
            )));
        }

        let calendar = ::laravel::resolve::<Calendar>().await?;

        check(&calendar, date, field)
    }
}

/// [`BusinessDay`] for an explicit calendar, such as `BusinessDay::of(Calendar::new(Country::Turkiye))`.
#[derive(Debug, Clone, Copy)]
pub struct BusinessDayIn(pub Calendar);

impl ValidationRule for BusinessDayIn {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match date_of(field)? {
            Some(date) => check(&self.0, date, field),
            None => Ok(()),
        }
    }
}

fn date_of(field: &Field<'_>) -> Result<Option<Date>, RuleError> {
    let Some(value) = field.value else {
        return Ok(None);
    };

    let Some(text) = value.as_str().map(str::trim) else {
        return match value {
            InputValue::Null => Ok(None),
            _ => Err(field.reject(NOT_A_DATE)),
        };
    };

    // Accept a timestamp too, such as `2026-03-20T09:30:00Z`, and check its date.
    let day = text
        .get(..10)
        .filter(|_| text.len() == 10 || text[10..].starts_with(['T', ' ']));

    day.and_then(|day| day.parse::<Date>().ok())
        .map(Some)
        .ok_or_else(|| field.reject(NOT_A_DATE))
}

fn check(calendar: &Calendar, date: Date, field: &Field<'_>) -> Result<(), RuleError> {
    match calendar.is_business_day(date) {
        Ok(true) => Ok(()),
        Ok(false) => Err(field.reject(NOT_A_BUSINESS_DAY)),
        Err(error) => Err(field.reject(Message::new(":attribute: :reason").with("reason", error.to_string()))),
    }
}
