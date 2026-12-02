//! Typed errors.

/// Result type used across the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong while computing holidays.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The country code is not one of the supported ISO 3166-1 alpha-2 codes.
    #[error("Unknown or unsupported country [{0}].")]
    UnknownCountry(String),
    /// The region code is not defined for the country.
    #[error("Unknown region [{region}] for country [{country}].")]
    UnknownRegion {
        /// The country's ISO code.
        country: &'static str,
        /// The region code that was asked for.
        region: String,
    },
    /// The year is outside the range the country's rules (or its embedded date table) cover.
    #[error("Holidays for [{country}] are available for {min} to {max}; {year} is outside that range.")]
    YearOutOfRange {
        /// The country's ISO code.
        country: &'static str,
        /// The year that was asked for.
        year: i16,
        /// First supported year.
        min: i16,
        /// Last supported year.
        max: i16,
    },
    /// A weekend specification could not be parsed.
    #[error("Invalid weekend [{0}]: use day names such as \"sat,sun\" or \"fri,sat\".")]
    InvalidWeekend(String),
    /// A date could not be parsed or the arithmetic left the supported calendar range.
    #[error("Invalid date: {0}")]
    Date(String),
}

impl From<jiff::Error> for Error {
    fn from(error: jiff::Error) -> Self {
        Self::Date(error.to_string())
    }
}
