# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.4] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.3] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). The
  `BusinessDay` rule checks for a null input with `InputValue::is_null()` instead of matching the `InputValue::Null`
  variant, which Laravel Rust 0.4 no longer exposes; `is_null()` exists in every supported Laravel Rust version.
  The package builds and its tests pass on 0.4.

## [0.1.2] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.1] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.1.0] - 2026-12-02

First release, the Laravel Rust counterpart of the PHP packages `spatie/holidays` and
`azuyalabs/yasumi`.

### Added

- Rule engine: fixed dates, nth and last weekday of a month, first weekday on or after a date,
  Western and Orthodox Easter offsets, one-off dates and custom rules; weekend observance
  (US nearest weekday) and substitute days (UK style, skipping days already taken).
- Islamic feasts from published tables: Türkiye's Ramazan and Kurban Bayramı from the Diyanet
  table for 2020 to 2035, with an error outside that range.
- 26 countries: AT, AU, BE, BR, CA, CH, CZ, DE (16 Länder), DK, ES, FI, FR (Alsace-Moselle), GB
  (England and Wales, Scotland, Northern Ireland), GR, IE, IN, IT, JP, MX, NL, NO, PL, PT, SE, TR,
  US. English and local names, stable keys and holiday kinds (public, bank, observance, half day).
- `Calendar`: holidays of a year, of a date or of a range, next holiday, business-day checks,
  adding and counting business days, configurable weekend.
- `laravel` feature (default): `HolidaysConfig` section (`HOLIDAYS_COUNTRY`, `HOLIDAYS_REGION`,
  `HOLIDAYS_WEEKEND`), `HolidaysServiceProvider` (calendar singleton), the `BusinessDay`
  validation rule and the `holidays:list` command.
- `minijinja` feature: `is_holiday`, `is_business_day` and `holiday_name` template functions.
- `serde` feature: serialization of `Holiday`, `HolidayKind` and `Country`.
