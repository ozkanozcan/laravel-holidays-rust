//! Supported countries and their regions.

use std::fmt;
use std::ops::RangeInclusive;
use std::str::FromStr;

use crate::calendar::Weekend;
use crate::countries;
use crate::error::{Error, Result};
use crate::holiday::Holiday;
use crate::rules::{PostFn, Rule};

/// A region with its own holidays, such as a German Land or Scotland.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Region {
    /// The code without the country prefix, such as `BY` for `DE-BY`.
    pub code: &'static str,
    /// The English name.
    pub name: &'static str,
    /// Other codes accepted for the region, such as `WLS` for England and Wales.
    pub aliases: &'static [&'static str],
}

/// Everything the engine needs to know about a country.
pub(crate) struct Definition {
    pub code: &'static str,
    pub name: &'static str,
    pub local_name: &'static str,
    pub language: &'static str,
    pub weekend: Weekend,
    pub regions: &'static [Region],
    pub rules: &'static [Rule],
    pub post: Option<PostFn>,
    pub years: RangeInclusive<i16>,
}

/// First year the rule engine supports by default.
pub const MIN_YEAR: i16 = 1980;
/// Last year the rule engine supports by default.
pub const MAX_YEAR: i16 = 2099;

macro_rules! countries {
    ($($variant:ident => $module:ident, $doc:literal,)*) => {
        /// A supported country, identified by its ISO 3166-1 alpha-2 code.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[non_exhaustive]
        pub enum Country {
            $(
                #[doc = $doc]
                $variant,
            )*
        }

        impl Country {
            /// Every supported country.
            pub const ALL: &'static [Country] = &[$(Country::$variant,)*];

            pub(crate) fn definition(self) -> &'static Definition {
                match self {
                    $(Country::$variant => &countries::$module::DEFINITION,)*
                }
            }
        }
    };
}

countries! {
    Australia => au, "Australia (`AU`): national holidays; state holidays are not modelled.",
    Austria => at, "Austria (`AT`).",
    Belgium => be, "Belgium (`BE`): the ten legal holidays.",
    Brazil => br, "Brazil (`BR`): national holidays; Carnival and Corpus Christi as bank days.",
    Canada => ca, "Canada (`CA`): federal general holidays of the Canada Labour Code.",
    Czechia => cz, "Czechia (`CZ`).",
    Denmark => dk, "Denmark (`DK`).",
    Finland => fi, "Finland (`FI`).",
    France => fr, "France (`FR`): national holidays.",
    Germany => de, "Germany (`DE`), with the 16 Länder as regions.",
    Greece => gr, "Greece (`GR`): Orthodox Easter based.",
    India => r#in, "India (`IN`): the three fixed national holidays only.",
    Ireland => ie, "Ireland (`IE`).",
    Italy => it, "Italy (`IT`).",
    Japan => jp, "Japan (`JP`), with substitute and sandwiched holidays.",
    Mexico => mx, "Mexico (`MX`): Ley Federal del Trabajo rest days, plus bank days.",
    Netherlands => nl, "The Netherlands (`NL`).",
    Norway => no, "Norway (`NO`).",
    Poland => pl, "Poland (`PL`).",
    Portugal => pt, "Portugal (`PT`).",
    Spain => es, "Spain (`ES`): national holidays; regional holidays are not modelled.",
    Sweden => se, "Sweden (`SE`).",
    Switzerland => ch, "Switzerland (`CH`): holidays observed in every canton.",
    Turkiye => tr, "Türkiye (`TR`), including half-day eves and the Diyanet feast table.",
    UnitedKingdom => gb, "The United Kingdom (`GB`), with England and Wales, Scotland and Northern Ireland as regions.",
    UnitedStates => us, "The United States (`US`): federal holidays.",
}

impl Country {
    /// Finds a country by its ISO 3166-1 alpha-2 code, ignoring case. `UK` is accepted for `GB`.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownCountry`] for an unsupported code.
    pub fn from_code(code: &str) -> Result<Self> {
        let code = code.trim();
        let code = if code.eq_ignore_ascii_case("UK") { "GB" } else { code };

        Self::ALL
            .iter()
            .copied()
            .find(|country| country.code().eq_ignore_ascii_case(code))
            .ok_or_else(|| Error::UnknownCountry(code.to_owned()))
    }

    /// The ISO 3166-1 alpha-2 code, such as `TR`.
    #[must_use]
    pub fn code(self) -> &'static str {
        self.definition().code
    }

    /// The English name, such as `Türkiye`.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.definition().name
    }

    /// The name in the country's language, such as `Türkiye` or `Deutschland`.
    #[must_use]
    pub fn local_name(self) -> &'static str {
        self.definition().local_name
    }

    /// The ISO 639-1 code of the language used for [`Holiday::local_name`].
    #[must_use]
    pub fn language(self) -> &'static str {
        self.definition().language
    }

    /// The country's usual weekend.
    #[must_use]
    pub fn weekend(self) -> Weekend {
        self.definition().weekend
    }

    /// Regions with holidays of their own. Empty for countries modelled only nationally.
    #[must_use]
    pub fn regions(self) -> &'static [Region] {
        self.definition().regions
    }

    /// The years this crate can compute for the country.
    ///
    /// The rule engine covers 1980 to 2099; Türkiye is limited to the years of the embedded
    /// Diyanet table of Islamic feasts.
    #[must_use]
    pub fn supported_years(self) -> RangeInclusive<i16> {
        self.definition().years.clone()
    }

    /// Finds one of the country's regions by code (`SCT`, `GB-SCT`, `gb-sct`) or alias.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownRegion`] when the country has no such region.
    pub fn region(self, code: &str) -> Result<&'static Region> {
        let trimmed = code.trim();
        let bare = trimmed
            .split_once('-')
            .filter(|(prefix, _)| prefix.eq_ignore_ascii_case(self.code()))
            .map_or(trimmed, |(_, rest)| rest);

        self.regions()
            .iter()
            .find(|region| {
                region.code.eq_ignore_ascii_case(bare)
                    || region.aliases.iter().any(|alias| alias.eq_ignore_ascii_case(bare))
            })
            .ok_or_else(|| Error::UnknownRegion {
                country: self.code(),
                region: code.to_owned(),
            })
    }

    /// The national holidays in `year`. Shorthand for `Calendar::new(country).holidays(year)`.
    ///
    /// # Errors
    ///
    /// [`Error::YearOutOfRange`] outside [`supported_years`](Self::supported_years).
    pub fn holidays(self, year: i16) -> Result<Vec<Holiday>> {
        crate::Calendar::new(self).holidays(year)
    }
}

impl fmt::Display for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for Country {
    type Err = Error;

    fn from_str(code: &str) -> Result<Self> {
        Self::from_code(code)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Country {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Country {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let code = String::deserialize(deserializer)?;

        Self::from_code(&code).map_err(serde::de::Error::custom)
    }
}
