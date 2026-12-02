//! The Laravel Rust integration: provider, config section, container, validation rule and
//! `holidays:list`.
#![cfg(feature = "laravel")]

use std::sync::Arc;

use jiff::civil::date;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel::validation::{Validate, ValidationError};
use laravel_holidays::{BusinessDay, Calendar, Country, HolidaysConfig, HolidaysServiceProvider, Weekend};
use serde::Serialize;

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(HolidaysServiceProvider);
        })
}

fn turkiye() -> Application {
    configure().with_env("HOLIDAYS_COUNTRY", "TR").create()
}

#[derive(Serialize, Validate)]
struct Delivery {
    #[validate(required, BusinessDay)]
    delivers_on: String,
}

#[derive(Serialize, Validate)]
struct OptionalDelivery {
    #[validate(BusinessDay)]
    delivers_on: Option<String>,
}

async fn errors_of(input: impl Validate + Sync) -> laravel::Result<Vec<String>> {
    match input.validate().await {
        Ok(()) => Ok(Vec::new()),
        Err(ValidationError::Invalid(errors)) => Ok(errors
            .errors()
            .into_iter()
            .flat_map(|(_, messages)| messages.iter().map(ToString::to_string).collect::<Vec<_>>())
            .collect()),
        Err(ValidationError::Failed(error)) => Err(error),
    }
}

#[laravel::test]
async fn the_config_section_has_defaults() {
    let app = configure().create();
    let section = app.config().section::<HolidaysConfig>().clone();

    assert_eq!(section.country, "US");
    assert_eq!(section.region, None);
    assert_eq!(section.weekend, None);
}

#[laravel::test]
async fn the_config_section_reads_the_environment() -> laravel::Result<()> {
    let app = configure()
        .with_envs([
            ("HOLIDAYS_COUNTRY", "gb"),
            ("HOLIDAYS_REGION", "SCT"),
            ("HOLIDAYS_WEEKEND", "fri,sat"),
        ])
        .create();
    let calendar = app.config().section::<HolidaysConfig>().calendar()?;

    assert_eq!(calendar.country(), Country::UnitedKingdom);
    assert_eq!(calendar.region().map(|region| region.code), Some("SCT"));
    assert_eq!(calendar.weekend(), Weekend::FRIDAY_SATURDAY);

    Ok(())
}

#[laravel::test(app = turkiye)]
async fn the_calendar_is_a_singleton_built_from_the_config(app: Application) -> laravel::Result<()> {
    let first: Arc<Calendar> = app.resolve::<Calendar>().await.into();
    let second: Arc<Calendar> = app.resolve::<Calendar>().await.into();

    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(first.country(), Country::Turkiye);
    assert!(first.is_holiday(date(2026, 10, 29))?);

    Ok(())
}

#[laravel::test]
async fn an_unknown_country_fails_when_the_calendar_is_resolved() {
    let app = configure().with_env("HOLIDAYS_COUNTRY", "XX").create();

    let result = app
        .scope(async || laravel::resolve::<Calendar>().await.map(|_| ()))
        .await;

    assert!(result.is_err_and(|error| error.to_string().contains("[XX]")));
}

#[laravel::test(app = turkiye)]
async fn the_business_day_rule_uses_the_configured_calendar(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        let working = Delivery {
            delivers_on: "2026-10-28".into(),
        };
        let republic_day = Delivery {
            delivers_on: "2026-10-29".into(),
        };
        let saturday = Delivery {
            delivers_on: "2026-10-31".into(),
        };
        let garbage = Delivery {
            delivers_on: "next week".into(),
        };
        let outside = Delivery {
            delivers_on: "2040-01-02".into(),
        };

        assert!(errors_of(working).await?.is_empty());
        assert_eq!(
            errors_of(republic_day).await?,
            ["The delivers on must be a business day."]
        );
        assert_eq!(errors_of(saturday).await?, ["The delivers on must be a business day."]);
        assert_eq!(errors_of(garbage).await?, ["The delivers on must be a valid date."]);
        assert!(errors_of(outside).await?[0].contains("2020 to 2035"));
        assert!(errors_of(OptionalDelivery { delivers_on: None }).await?.is_empty());

        Ok(())
    })
    .await
}

fn bavaria() -> Calendar {
    let germany = Calendar::new(Country::Germany);

    germany.with_region("BY").unwrap_or(germany)
}

#[laravel::test]
async fn the_business_day_rule_accepts_an_explicit_calendar() -> laravel::Result<()> {
    #[derive(Serialize, Validate)]
    struct GermanDelivery {
        #[validate(BusinessDay::of(bavaria()))]
        delivers_on: String,
    }

    let epiphany = GermanDelivery {
        delivers_on: "2026-01-06T09:00:00Z".into(),
    };
    let next_day = GermanDelivery {
        delivers_on: "2026-01-07".into(),
    };

    assert_eq!(errors_of(epiphany).await?, ["The delivers on must be a business day."]);
    assert!(errors_of(next_day).await?.is_empty());

    Ok(())
}

#[laravel::test(app = turkiye)]
async fn the_list_command_prints_the_configured_calendar(app: Application) {
    app.command("holidays:list 2026")
        .await
        .assert_successful()
        .assert_output_contains("2026-10-29  Thu  Republic Day / Cumhuriyet Bayramı [public]")
        .assert_output_contains("2026-03-19  Thu  Eve of Ramadan Feast / Ramazan Bayramı Arifesi [half_day]");
}

#[laravel::test(app = turkiye)]
async fn the_list_command_accepts_another_country_and_region(app: Application) {
    app.command("holidays:list 2026 --country=GB --region=SCT")
        .await
        .assert_successful()
        .assert_error_output_contains("Holidays in United Kingdom (Scotland), 2026")
        .assert_output_contains("2026-12-28  Mon  Boxing Day [public, observed for 2026-12-26]");
}

#[laravel::test(app = turkiye)]
async fn the_list_command_fails_outside_the_supported_years(app: Application) {
    app.command("holidays:list 2040")
        .await
        .assert_failed()
        .assert_error_output_contains("2020 to 2035");
}

#[cfg(feature = "minijinja")]
#[test]
fn the_template_functions_use_the_calendar() -> Result<(), laravel::view::minijinja::Error> {
    use laravel::view::minijinja::Environment;

    let mut environment = Environment::new();
    laravel_holidays::integration::views::register(&mut environment, Calendar::new(Country::Turkiye));

    let rendered = environment.render_str(
        "{{ is_holiday('2026-10-29') }} {{ is_business_day('2026-10-28') }} {{ holiday_name('2026-10-29') }} \
         {{ holiday_name('2026-10-29', 'tr') }} {{ holiday_name('2026-10-27') is none }}",
        (),
    )?;

    assert_eq!(rendered, "True True Republic Day Cumhuriyet Bayramı True");
    assert!(environment.render_str("{{ is_holiday('soon') }}", ()).is_err());

    Ok(())
}
