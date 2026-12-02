use ::laravel::config::Section;

use crate::calendar::{Calendar, Weekend};
use crate::error::Result;

/// The `holidays` configuration section, read from the environment.
///
/// Override single fields in `src/app.rs` with
/// `config.section_mut::<HolidaysConfig>().country = "TR".into()`.
#[derive(Debug, Clone, Section)]
pub struct HolidaysConfig {
    /// ISO 3166-1 alpha-2 country code, such as `TR`, `US` or `DE`.
    #[env("HOLIDAYS_COUNTRY", default = "US")]
    pub country: String,
    /// Region code, such as `BY` for Bavaria or `SCT` for Scotland. Empty for national holidays only.
    #[env("HOLIDAYS_REGION")]
    pub region: Option<String>,
    /// Weekend days, such as `sat,sun` or `fri,sat`. Empty for the country's usual weekend.
    #[env("HOLIDAYS_WEEKEND")]
    pub weekend: Option<String>,
}

impl HolidaysConfig {
    /// The calendar this section describes.
    ///
    /// # Errors
    ///
    /// Fails for an unknown country, region or weekend.
    pub fn calendar(&self) -> Result<Calendar> {
        let mut calendar = Calendar::for_code(&self.country)?;

        if let Some(region) = self.region.as_deref().filter(|region| !region.trim().is_empty()) {
            calendar = calendar.with_region(region)?;
        }

        if let Some(weekend) = self.weekend.as_deref().filter(|weekend| !weekend.trim().is_empty()) {
            calendar = calendar.with_weekend(weekend.parse::<Weekend>()?);
        }

        Ok(calendar)
    }
}
