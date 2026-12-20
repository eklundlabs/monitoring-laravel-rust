use laravel::Application;
use laravel::console::{Console, command};
use laravel::http::client;
use serde_json::{Value, json};

use crate::{MonitoringConfig, env_file, sdk};

const KEY: &str = "EKLUNDLABS_MONITORING_KEY";

/// Connect this application to Eklund Labs Monitoring with a setup code
#[command("eklundlabs-monitoring:install")]
pub async fn install(
    /// The setup code from the site's page in Monitoring (elms_...)
    code: String,
    console: &mut Console,
    app: &Application,
) -> laravel::Result<()> {
    let config = app.config().section::<MonitoringConfig>().clone();
    let url = config.url();

    let response = client::post(format!("{url}/ingest/setup"))
        .accept_json()
        .json(json!({ "code": code }))
        .await
        .map_err(|error| {
            laravel::Error::msg(format!("Monitoring at {url} couldn't be reached: {error}"))
        })?;
    let answer: Value = response.json().unwrap_or_default();
    let Some(key) = answer["key"].as_str().filter(|_| response.successful()) else {
        return Err(laravel::Error::msg(
            "the setup code is unknown, used or expired: copy a new prompt from Monitoring",
        ));
    };

    let root = &app.config().app.base_path;
    env_file::set(&root.join(".env"), KEY, key, true)?;
    // .env.example names the variable without its value
    env_file::set(&root.join(".env.example"), KEY, "", false)?;
    console.success(format!(
        "Connected to {}. The key is in .env.",
        answer["site"]["name"].as_str().unwrap_or("the site")
    ));

    ping(&config, key, app, console).await
}

/// Send a test ping to Eklund Labs Monitoring
#[command("eklundlabs-monitoring:test")]
pub async fn test(console: &mut Console, app: &Application) -> laravel::Result<()> {
    let config = app.config().section::<MonitoringConfig>().clone();
    let Some(key) = config.key() else {
        return Err(laravel::Error::msg(format!(
            "{KEY} is not set: copy the key from the site's page in Monitoring into .env"
        )));
    };

    ping(&config, key, app, console).await
}

/// Sends a ping with the key, so the site's page in Monitoring shows the
/// connection, and says what is wrong when it fails.
async fn ping(
    config: &MonitoringConfig,
    key: &str,
    app: &Application,
    console: &mut Console,
) -> laravel::Result<()> {
    let url = config.url();
    let env = config
        .env
        .clone()
        .unwrap_or_else(|| app.config().app.env.to_string());

    let response = client::post(format!("{url}/ingest/ping"))
        .accept_json()
        .token(key)
        .json(json!({
            "stack": "laravel-rust",
            "sdk": sdk(),
            "env": env,
            "host": std::env::var("HOSTNAME").unwrap_or_default(),
            "laravel": laravel::VERSION,
        }))
        .await
        .map_err(|error| {
            laravel::Error::msg(format!("Monitoring at {url} couldn't be reached: {error}"))
        })?;
    let answer: Value = response.json().unwrap_or_default();

    if response.status() == 401 {
        return Err(laravel::Error::msg(format!(
            "Monitoring doesn't know the key in {KEY}: copy it again from the site's page"
        )));
    }
    if !response.successful() {
        return Err(laravel::Error::msg(format!(
            "Monitoring answered {}: {}",
            response.status(),
            answer["error"].as_str().unwrap_or_default()
        )));
    }
    console.success(format!(
        "Test ping received. This application reports to {}.",
        answer["site"]["name"].as_str().unwrap_or("the site")
    ));

    Ok(())
}
