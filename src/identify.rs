use std::marker::PhantomData;

use laravel::auth::Authenticatable;
use laravel::http::{Middleware, Next, Request, Response};
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// Middleware that records which user a request came from, so Monitoring
/// can show the requests and errors of one user. Append it to the `web`
/// group with the application's user type:
///
/// ```ignore
/// middleware.web(|web| {
///     web.append(monitoring::identify::<User>());
/// });
/// ```
pub fn identify<U: Authenticatable>() -> Identify<U> {
    Identify(PhantomData)
}

/// The middleware that [`identify`] returns.
pub struct Identify<U>(PhantomData<fn() -> U>);

impl<U> Clone for Identify<U> {
    fn clone(&self) -> Self {
        Self(PhantomData)
    }
}

impl<U: Authenticatable> Middleware for Identify<U> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        // A user who can't be loaded is the handler's problem to report.
        if let Ok(Some(user)) = request.user::<U>().await
            && let Ok(id) = serde_json::to_value(user.auth_id())
        {
            let id = match id {
                serde_json::Value::String(id) => id,
                other => other.to_string(),
            };
            tracing::Span::current().set_attribute("enduser.id", id);
        }

        Ok(next.run(request).await)
    }
}
