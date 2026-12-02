use ::laravel::console::{Console, command};
use ::laravel::container::Inject;

use crate::calendar::Calendar;

/// List the holidays of a year for the configured calendar, or for another country and region.
#[command("holidays:list")]
pub async fn holidays_list(
    /// The year (defaults to the current year).
    year: Option<i16>,
    /// ISO country code, overriding HOLIDAYS_COUNTRY.
    #[arg(long)]
    country: Option<String>,
    /// Region code, overriding HOLIDAYS_REGION.
    #[arg(long)]
    region: Option<String>,
    console: &mut Console,
    configured: Inject<Calendar>,
) -> u8 {
    let calendar = match calendar_for(*configured, country.as_deref(), region.as_deref()) {
        Ok(calendar) => calendar,
        Err(error) => {
            console.error(error.to_string());

            return 1;
        }
    };

    let year = year.unwrap_or_else(|| ::laravel::now().year());

    match calendar.holidays(year) {
        Ok(holidays) => {
            let country = calendar.country();
            let region = calendar
                .region()
                .map(|region| format!(" ({})", region.name))
                .unwrap_or_default();

            console.info(format!("Holidays in {}{region}, {year}:", country.name()));

            for holiday in holidays {
                let local = if holiday.local_name == holiday.name {
                    String::new()
                } else {
                    format!(" / {}", holiday.local_name)
                };
                let observed = holiday
                    .observed_from
                    .map(|date| format!(", observed for {date}"))
                    .unwrap_or_default();

                console.line(format!(
                    "{}  {}  {}{local} [{}{observed}]",
                    holiday.date,
                    holiday.date.strftime("%a"),
                    holiday.name,
                    holiday.kind,
                ));
            }

            0
        }
        Err(error) => {
            console.error(error.to_string());

            1
        }
    }
}

fn calendar_for(configured: Calendar, country: Option<&str>, region: Option<&str>) -> crate::Result<Calendar> {
    let mut calendar = match country.filter(|country| !country.is_empty()) {
        Some(code) => Calendar::for_code(code)?.with_weekend(configured.weekend()),
        None => configured,
    };

    if let Some(region) = region.filter(|region| !region.is_empty()) {
        calendar = calendar.with_region(region)?;
    }

    Ok(calendar)
}
