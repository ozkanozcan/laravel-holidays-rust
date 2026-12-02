//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::Calendar`], [`crate::Country`]) never depends on it.

mod command;
mod config;
mod provider;
mod rule;
#[cfg(feature = "minijinja")]
pub mod views;

pub use config::HolidaysConfig;
pub use provider::HolidaysServiceProvider;
pub use rule::{BusinessDay, BusinessDayIn};
