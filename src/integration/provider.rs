use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::calendar::Calendar;
use crate::integration::config::HolidaysConfig;

/// Registers the `holidays` config section, a [`Calendar`] singleton and `holidays:list`.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_holidays::HolidaysServiceProvider);
/// })
/// ```
///
/// Resolve the calendar anywhere with `laravel::resolve::<Calendar>().await?` or
/// `Inject<Calendar>`. With the `minijinja` feature the provider also registers the template
/// functions of [`views`](crate::integration::views).
#[derive(Debug, Clone, Copy, Default)]
pub struct HolidaysServiceProvider;

impl ServiceProvider for HolidaysServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| -> ::laravel::Result<Calendar> {
            Ok(app.config().section::<HolidaysConfig>().calendar()?)
        });

        #[cfg(feature = "minijinja")]
        if let Ok(calendar) = app.config().section::<HolidaysConfig>().calendar() {
            app.views()
                .minijinja(move |environment| crate::integration::views::register(environment, calendar));
        }

        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
