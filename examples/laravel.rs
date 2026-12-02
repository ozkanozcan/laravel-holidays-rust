//! Resolves the configured calendar from the container and validates a business day.
//!
//! ```shell
//! HOLIDAYS_COUNTRY=TR cargo run --example laravel
//! ```
//!
//! In a real application the provider is registered in `src/app.rs` and the rule is used in an
//! input struct; this example boots a minimal application and validates one value directly.

use laravel::Application;
use laravel::validation::{Validate, ValidationError};
use laravel_holidays::jiff::civil::date;
use laravel_holidays::{BusinessDay, Calendar, HolidaysServiceProvider};

#[derive(serde::Serialize, Validate)]
struct Delivery {
    #[validate(required, BusinessDay)]
    delivers_on: String,
}

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(HolidaysServiceProvider);
        })
        .create();

    app.scope(async || {
        let calendar = laravel::resolve::<Calendar>().await?;
        let today = date(2026, 10, 28);

        println!("Calendar: {}", calendar.country().name());
        println!("Next holiday after {today}: {:?}", calendar.next_holiday(today)?);

        let delivery = Delivery {
            delivers_on: "2026-12-25".to_owned(),
        };

        match delivery.validate().await {
            Ok(()) => println!("{} is a business day.", delivery.delivers_on),
            Err(ValidationError::Invalid(errors)) => println!("Invalid: {errors:?}"),
            Err(ValidationError::Failed(error)) => return Err(error),
        }

        Ok(())
    })
    .await
}
