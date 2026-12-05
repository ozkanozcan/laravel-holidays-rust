# laravel-holidays

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

Public holidays and business days for [Laravel Rust](https://laravel.com/rust): 26 countries,
regional calendars, localized names and business-day arithmetic, with a framework-independent
core. It is the Rust counterpart of the PHP packages
[`spatie/holidays`](https://github.com/spatie/holidays) and
[`azuyalabs/yasumi`](https://github.com/azuyalabs/yasumi).

Holidays are computed from rules (fixed dates, nth weekdays, Western and Orthodox Easter,
weekend observance and substitute days), not copied from data files. The only embedded dates
are the Islamic feasts Türkiye observes, from the table the Presidency of Religious Affairs
(Diyanet) publishes.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x and 0.2.x) is in beta and its API may change before
> 1.0. All framework code in this crate lives in the `integration` module behind the `laravel`
> feature, so a framework change only touches that layer. The core calendar does not depend on
> the framework.

## Installation

```shell
cargo add laravel-holidays
```

Use only the calendar, without Laravel Rust:

```shell
cargo add laravel-holidays --no-default-features
```

## Register the provider

Laravel Rust has no package auto-discovery. Add the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_holidays::HolidaysServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(HolidaysServiceProvider);
})
```

The provider registers the `holidays` config section, a `Calendar` singleton in the container and
the `holidays:list` command. With the `minijinja` feature it also registers template functions.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `HOLIDAYS_COUNTRY` | `US` | ISO 3166-1 alpha-2 code, such as `TR`, `DE` or `GB`. |
| `HOLIDAYS_REGION` | none | Region code, such as `BY` (Bavaria) or `SCT` (Scotland). Without it only nationwide holidays apply. |
| `HOLIDAYS_WEEKEND` | country's weekend | Weekend days for business-day helpers, such as `sat,sun` or `fri,sat`. |

An unknown country, region or weekend fails when the `Calendar` is first resolved.

## Usage in Laravel Rust

Resolve the configured calendar anywhere:

```rust
use laravel::container::Inject;
use laravel_holidays::Calendar;

pub async fn delivery_date(calendar: Inject<Calendar>) -> laravel::Result<String> {
    let today = laravel::now().date();
    let ships_on = calendar.add_business_days(today, 3)?;

    Ok(format!("Ships on {ships_on}"))
}
```

Validate that a date is a business day (not a weekend day, not a public or bank holiday):

```rust
use laravel::time::civil::Date;
use laravel_holidays::{BusinessDay, Calendar, Country};

#[laravel::input]
#[validate(anyone)]
pub struct StoreDelivery {
    #[validate(required, today_or_after, BusinessDay)]
    pub delivers_on: Date,
}
```

The default message is "The :attribute must be a business day." Override it per field with
`BusinessDay.message("...")`. `BusinessDay::of(Calendar::new(Country::Germany))` checks against a
calendar other than the configured one.

List a year from the console:

```shell
cargo run -- holidays:list 2026
cargo run -- holidays:list 2026 --country=GB --region=SCT
```

### Templates

With the `minijinja` feature, views get three functions that use the configured calendar:

```html
{% if is_holiday(order.ships_on) %}Ships after {{ holiday_name(order.ships_on) }}{% endif %}
{{ holiday_name("2026-10-29", "tr") }}   {# Cumhuriyet Bayramı #}
{% if not is_business_day(delivery.date) %}Closed{% endif %}
```

## Usage without the framework

```rust
use jiff::civil::date;
use laravel_holidays::{Calendar, Country, HolidayKind};

let turkiye = Calendar::new(Country::Turkiye);

for holiday in turkiye.holidays(2026)? {
    println!("{} {} / {} ({})", holiday.date, holiday.name, holiday.local_name, holiday.kind);
}

assert!(turkiye.is_holiday(date(2026, 10, 29))?);
assert_eq!(turkiye.holidays_on(date(2026, 10, 28))?[0].kind, HolidayKind::HalfDay);

let bavaria = Calendar::new(Country::Germany).with_region("BY")?;
assert_eq!(bavaria.add_business_days(date(2026, 1, 5), 1)?, date(2026, 1, 7));
assert_eq!(bavaria.business_days_between(date(2026, 1, 1), date(2026, 2, 1))?, 20);

let next = laravel_holidays::next_holiday(Country::UnitedStates, date(2026, 6, 20))?;
assert_eq!(next.map(|holiday| holiday.date), Some(date(2026, 7, 3))); // 4 July observed
```

| API | Meaning |
| --- | --- |
| `holidays(country, year)`, `Calendar::holidays(year)` | Every holiday of the year, in date order. |
| `is_holiday(country, date)`, `Calendar::is_holiday(date)` | Public or bank holiday on that date. |
| `next_holiday(country, date)`, `Calendar::next_holiday(date)` | First public or bank holiday after the date. |
| `between(country, from, to)`, `Calendar::between(from, to)` | Holidays in a range, both ends included. |
| `Calendar::holiday(date)`, `Calendar::holidays_on(date)` | The holiday (or every entry, half days included) on a date. |
| `Calendar::is_business_day(date)`, `next_business_day(date)` | Working-day checks. |
| `Calendar::add_business_days(date, n)` | Moves `n` business days forwards or backwards. |
| `Calendar::business_days_between(from, to)` | Counts business days from `from` (included) to `to` (excluded). |
| `Calendar::with_region(code)`, `with_weekend(weekend)` | Narrow to a region; replace the weekend (`"fri,sat".parse::<Weekend>()`). |
| `easter(year)`, `orthodox_easter(year)` | Western and Orthodox Easter Sunday. |

Each `Holiday` has a `date`, a stable `key` (such as `christmas_day`), an English `name`, a
`local_name` in the country's language, a `kind` and, for observed or substitute days,
`observed_from` (the date the holiday itself fell on).

### Holiday kinds

| Kind | Business day? | Examples |
| --- | --- | --- |
| `Public` | no | Statutory holidays. |
| `Bank` | no | Bank closing days and de facto days off: Irish Good Friday, Swedish Midsummer Eve, Brazilian Carnival. |
| `HalfDay` | yes | Turkish *arife* afternoons and 28 October. |
| `Observance` | yes | Dutch Liberation Day, Portuguese Carnival. |

### Countries

| Code | Country | Regions | Notes |
| --- | --- | --- | --- |
| AT | Austria | | |
| AU | Australia | | National holidays only; state holidays are not modelled. |
| BE | Belgium | | The ten legal holidays, Dutch names. |
| BR | Brazil | | National; Carnival and Corpus Christi as bank days. |
| CA | Canada | | Federal holidays of the Canada Labour Code, French local names. |
| CH | Switzerland | | Holidays observed in every canton (1 January, Ascension, 1 August, 25 December). Cantonal holidays are not modelled yet. |
| CZ | Czechia | | |
| DE | Germany | all 16 Länder | |
| DK | Denmark | | |
| ES | Spain | | National holidays; regional days change yearly and are not modelled. |
| FI | Finland | | |
| FR | France | `AM` Alsace-Moselle | |
| GB | United Kingdom | `ENG` England and Wales, `SCT` Scotland, `NIR` Northern Ireland | Substitute days and one-off bank holidays since 2020. |
| GR | Greece | | Orthodox Easter. |
| IE | Ireland | | Irish names. |
| IN | India | | Only the fixed national holidays: 26 January, 15 August, 2 October. |
| IT | Italy | | St Francis (4 October) from 2026. |
| JP | Japan | | Happy Monday rules, substitute and citizens' holidays, equinoxes. |
| MX | Mexico | | Ley Federal del Trabajo rest days, plus bank days. |
| NL | Netherlands | | |
| NO | Norway | | |
| PL | Poland | | Christmas Eve from 2025. |
| PT | Portugal | | |
| SE | Sweden | | |
| TR | Türkiye | | Ramazan and Kurban Bayramı from the Diyanet table, half-day eves. |
| US | United States | | Federal holidays, observed on the nearest weekday. |

Every country uses a Saturday-Sunday weekend; `with_weekend` (or `HOLIDAYS_WEEKEND`) changes it.

### Supported years

The rules cover 1980 to 2099. Known law changes are applied by year (such as Juneteenth from 2021
or Japan's moved holidays), but years before 2020 are verified only for Japan (from 1980), the
United States (from 2011) and the United Kingdom (from 2021).
Türkiye's Islamic feasts depend on the lunar calendar and come from Diyanet's published table,
so Türkiye covers **2020 to 2035**; any other year returns `Error::YearOutOfRange`. Japan's
equinox days use the standard approximation the Cabinet Office's dates have matched since 1980;
the official dates are announced a year ahead.

## Feature flags

| Feature | Default | Adds |
| --- | --- | --- |
| `laravel` | yes | Config section, service provider, `BusinessDay` rule, `holidays:list`. Enables `serde`. |
| `minijinja` | no | Template functions `is_holiday`, `is_business_day`, `holiday_name`. |
| `serde` | with `laravel` | `Serialize` for `Holiday`, `HolidayKind` and `Country`. |

## Testing

```shell
cargo test
cargo test --no-default-features
cargo test --features minijinja
```

The tests assert the full holiday list of every country for 2025 and 2026 against government
sources and an independent dataset; [`tests/README.md`](tests/README.md) lists the references and
the intentional differences.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-holidays-rust): I reply within one working day.

## License

MIT. See [LICENSE](LICENSE).
