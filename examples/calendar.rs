//! Lists holidays and works with business days, without the framework.
//!
//! ```shell
//! cargo run --example calendar -- TR 2026
//! cargo run --example calendar -- GB 2026 SCT
//! ```

use laravel_holidays::jiff::civil::date;
use laravel_holidays::{Calendar, Country};

fn main() -> Result<(), laravel_holidays::Error> {
    let mut args = std::env::args().skip(1);
    let country = Country::from_code(&args.next().unwrap_or_else(|| "TR".to_owned()))?;
    let year = args.next().and_then(|year| year.parse().ok()).unwrap_or(2026);
    let mut calendar = Calendar::new(country);

    if let Some(region) = args.next() {
        calendar = calendar.with_region(&region)?;
    }

    println!("{} ({}), {year}", country.name(), country.local_name());

    for holiday in calendar.holidays(year)? {
        println!(
            "{}  {:<45} {:<45} {}",
            holiday.date, holiday.name, holiday.local_name, holiday.kind
        );
    }

    let start = date(year, 12, 20);
    println!(
        "\n5 business days after {start}: {}",
        calendar.add_business_days(start, 5)?
    );
    println!(
        "Business days in {year}: {}",
        calendar.business_days_between(date(year, 1, 1), date(year + 1, 1, 1))?
    );

    Ok(())
}
