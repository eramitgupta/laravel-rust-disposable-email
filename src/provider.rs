use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// The package's service provider.
///
/// Register it in your application's `src/app.rs`:
///
/// ```
/// use laravel::Application;
///
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(erag_disposable::DisposableEmailServiceProvider);
///     });
/// ```
///
/// `config` loads [`Config`](crate::Config) from the `DISPOSABLE_EMAIL_*` variables, and
/// `register` adds the `erag:sync-disposable-email-list` and `disposable:stats` commands. The
/// application's `with_config` runs afterwards and can change any setting.
#[derive(Clone, Copy, Debug, Default)]
pub struct DisposableEmailServiceProvider;

impl ServiceProvider for DisposableEmailServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
