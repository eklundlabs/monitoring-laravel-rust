# Eklund Labs Monitoring for Laravel Rust

Sends what a [Laravel Rust](https://laravel.com/rust) application does to
[Eklund Labs Monitoring](https://monitoring.eklundlabs.dev): requests, queued
jobs, commands, scheduled tasks, queries, cache calls, outgoing requests,
emails, logs and errors.

Laravel traces all of that itself. This package points the traces at your
site in Monitoring and adds commands to connect the application and test the
connection.

## Install

```sh
cargo add monitoring-laravel-rust --git https://github.com/eklundlabs/monitoring-laravel-rust
```

Add the provider in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(monitoring::MonitoringServiceProvider);
    })
```

Then connect the application with the setup code from the site's page in
Monitoring. The command writes `EKLUNDLABS_MONITORING_KEY` to `.env` and
sends a test ping:

```sh
cargo run -- eklundlabs-monitoring:install elms_...
```

Set the same key where the application is deployed. Without a key the
package does nothing. The package turns on Laravel's `opentelemetry`
feature, so you don't add it yourself.

## Users

To see which user a request or an error came from, append `identify` to the
`web` middleware with your user type:

```rust
.with_middleware(|middleware, _| {
    middleware.web(|web| {
        web.append(monitoring::identify::<User>());
    });
})
```

The request that logs a user in is recorded without the user; the requests
after it have it.

## Configuration

| Variable | Default | |
| --- | --- | --- |
| `EKLUNDLABS_MONITORING_KEY` | | The site's key. |
| `EKLUNDLABS_MONITORING_ENV` | `APP_ENV` | The environment shown in Monitoring. |
| `EKLUNDLABS_MONITORING_RELEASE` | | The release, such as a version or commit. Errors are grouped by it. |
| `EKLUNDLABS_MONITORING_ENABLED` | `true` | Set to `false` to send nothing, in tests for example. |
| `EKLUNDLABS_MONITORING_URL` | `https://monitoring.eklundlabs.dev` | Where Monitoring runs. |

Laravel exports traces to one place. An application that sets
`OTEL_EXPORTER_OTLP_ENDPOINT` or `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` keeps
exporting there, and nothing reaches Monitoring. Sampling follows
`OTEL_TRACES_SAMPLER`.

## Commands

```sh
cargo run -- eklundlabs-monitoring:install <code>   # connect with a setup code
cargo run -- eklundlabs-monitoring:test             # send a test ping
```

## Requirements

Laravel Rust 0.4.
