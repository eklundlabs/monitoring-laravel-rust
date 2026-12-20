//! Sends what a Laravel Rust application does to Eklund Labs Monitoring:
//! requests, queued jobs, commands, scheduled tasks, queries, cache calls,
//! outgoing requests, emails, logs and errors.
//!
//! Laravel traces all of that itself. This package points the traces at the
//! site whose key is in `EKLUNDLABS_MONITORING_KEY` and adds commands to
//! connect an application and test the connection.
//!
//! ```ignore
//! // src/app.rs
//! Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(monitoring::MonitoringServiceProvider);
//!     })
//! ```

mod commands;
mod env_file;
mod identify;

use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use identify::{Identify, identify};

/// The version of this package, which Monitoring shows on the site's page.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The package's settings, read from the environment.
#[derive(Debug, Clone, Section)]
pub struct MonitoringConfig {
    /// Where Monitoring runs.
    #[env(
        "EKLUNDLABS_MONITORING_URL",
        default = "https://monitoring.eklundlabs.dev"
    )]
    pub url: String,
    /// The site's key. Without it the package sends nothing.
    #[env("EKLUNDLABS_MONITORING_KEY")]
    pub key: Option<String>,
    /// The environment shown in Monitoring, which is `APP_ENV` when unset.
    #[env("EKLUNDLABS_MONITORING_ENV")]
    pub env: Option<String>,
    /// The release, such as a version or commit, which errors are grouped by.
    #[env("EKLUNDLABS_MONITORING_RELEASE")]
    pub release: Option<String>,
    /// Set to `false` to send nothing, in tests for example.
    #[env("EKLUNDLABS_MONITORING_ENABLED", default = true)]
    pub enabled: bool,
}

impl MonitoringConfig {
    pub(crate) fn url(&self) -> &str {
        self.url.trim_end_matches('/')
    }

    pub(crate) fn key(&self) -> Option<&str> {
        self.key.as_deref().filter(|key| !key.is_empty())
    }
}

/// The package. Add it in `src/app.rs` with `with_providers`.
pub struct MonitoringServiceProvider;

impl ServiceProvider for MonitoringServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);

        let own = config.section::<MonitoringConfig>().clone();
        let Some(key) = own.key().filter(|_| own.enabled) else {
            return;
        };

        let environment = own
            .env
            .clone()
            .unwrap_or_else(|| config.app.env.to_string());
        let root = config.app.base_path.to_string_lossy().into_owned();
        let otel = &mut config.opentelemetry;

        // An application that already exports its traces somewhere keeps
        // doing so: Laravel exports to one place.
        if otel.endpoint.is_none() {
            otel.endpoint = Some(format!("{}/ingest/otlp/v1/traces", own.url()));
            otel.headers = [("Authorization".to_owned(), format!("Bearer {key}"))].into();
        }

        let mut describe = |name: &str, value: Option<String>| {
            if let Some(value) = value.filter(|value| !value.is_empty()) {
                otel.resource_attributes
                    .entry(name.to_owned())
                    .or_insert(value);
            }
        };
        describe("eklundlabs.package", Some(sdk()));
        // errors are placed by file, named from the application's root
        describe("eklundlabs.root", Some(root));
        describe("deployment.environment.name", Some(environment));
        describe("service.version", own.release);
        describe("host.name", std::env::var("HOSTNAME").ok());
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}

pub(crate) fn sdk() -> String {
    format!("monitoring-laravel-rust@{VERSION}")
}
