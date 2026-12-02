# Test references

`tests/countries.rs` asserts the complete holiday list of every country for 2025 and 2026, plus
the regional calendars of the United Kingdom, six German Länder and Alsace-Moselle. Each list was
compared, date by date, with the references below on 2026-12-02. No code or data table was copied
from them: the crate computes every date from rules, except Türkiye's Islamic feasts (see below).

## Government sources (exact match)

| Country | Reference | Checked |
| --- | --- | --- |
| TR | Diyanet İşleri Başkanlığı, "Resmi Tatiller" page for each year, <https://vakithesaplama.diyanet.gov.tr/> | Every date of 2022 to 2035, including the half-day eves, matches. |
| GB | GOV.UK bank holidays, <https://www.gov.uk/bank-holidays.json> | Every date of 2021 to 2029 for England and Wales, Scotland and Northern Ireland matches. |
| JP | Cabinet Office holiday list, <https://www8.cao.go.jp/chosei/shukujitsu/syukujitsu.csv> | Every date of 1980 to 2027 matches, including substitute and citizens' holidays. |
| US | OPM federal holidays, <https://www.opm.gov/policy-data-oversight/pay-leave/federal-holidays/> | 2011 to 2030 match (Inauguration Day, a Washington DC area holiday, is not modelled). |
| CA | Canada Labour Code, section 166, <https://laws-lois.justice.gc.ca/eng/acts/L-2/section-166.html> | The list of federal general holidays. |

## Independent dataset (cross-check)

All other countries, and 2025/2026 of the ones above, were compared with the Nager.Date public
holiday API (<https://date.nager.at/api/v3/PublicHolidays/{year}/{country}>, MIT-licensed data),
using its nationwide (`global`) entries. The differences are intentional:

| Country | Difference | Why |
| --- | --- | --- |
| TR | We add the half-day eves (*arife*) and 28 October afternoon. | Official half days per Diyanet and Law 2429. |
| GB | We list New Year's Day nationally. | It is a bank holiday in all three regions. |
| BE | We list Whit Sunday; we omit Good Friday, the day after Ascension and 26 December. | Those three are banking-sector closing days, not legal holidays. |
| GR | We omit Whit Sunday. | A Sunday, not listed as a public holiday by the Ministry of Labour. |
| CA | We add Remembrance Day and Boxing Day (observed 2026-12-28). | Federal general holidays under the Canada Labour Code. |
| AU | We list Anzac Day 2026 (Saturday). | National holiday; substitutes are a state matter. |
| MX | We add All Souls' Day and Our Lady of Guadalupe as bank days. | CNBV bank closing days. |
| JP | We list holidays that fall on a Sunday and the 2026-09-22 citizens' holiday. | Matches the Cabinet Office list. |
| SE, FI | Midsummer Eve, Christmas Eve (and New Year's Eve in SE) are bank days, not public holidays. | Not statutory; days off by custom. |

python-holidays (MIT) and yasumi (MIT) were used only as documentation of which holidays each
country has; their code and data were not used.

## India

Only the three fixed national holidays (26 January, 15 August, 2 October) are modelled. Nager.Date
has no data for India; the dates are fixed by the central government and need no cross-check.

## Edge cases (`tests/rules.rs`)

- Easter: Western 2025-04-20 and 2026-04-05; Orthodox 2025-04-20 and 2026-04-12; more years for both.
- US observed days (Saturday to Friday, Sunday to Monday, New Year's Day observed on the previous
  31 December).
- UK substitute days that skip a day already taken (2022 and 2027 Christmas, Scotland 2027).
- Japan substitute and citizens' holidays; Greek Labour Day moved out of Easter week (2021, 2024).
- Türkiye: two Ramazan Bayramı in 2033, an error outside 2020 to 2035.
- Business days with Saturday-Sunday and Friday-Saturday weekends.
