use laravel::http::client;
use laravel::prelude::*;

use crate::config::services::Operations;

pub struct Alert {
    pub title: &'static str,
    pub body: String,
}

/// Publish an operator alert to an ntfy-compatible topic (a Sabiá topic or ntfy itself).
/// Without `REDOAALI_ALERT_URL` the alert only reaches the error log.
pub async fn send(settings: &Operations, alert: &Alert) -> laravel::Result<()> {
    tracing::error!(title = alert.title, body = %alert.body, "RedoaAli operator alert");
    let Some(url) = settings.alert_url.as_deref().filter(|url| !url.is_empty()) else {
        return Ok(());
    };
    let mut request = client::post(url)
        .header("title", alert.title)
        .header("priority", "high")
        .header("tags", "warning")
        .header("idempotency-key", format!("redoaali-alert-{}", laravel::str::uuid()))
        .timeout(10.seconds());
    if let Some(token) = settings.alert_token.as_deref().filter(|token| !token.is_empty()) {
        request = request.token(token);
    }
    let response = request
        .body(alert.body.clone(), "text/plain; charset=utf-8")
        .await
        .map_err(|error| laravel::Error::msg(format!("Alert topic: {error}")))?;
    if !response.successful() {
        return Err(laravel::Error::msg(format!(
            "Alert topic answered {}",
            response.status()
        )));
    }
    Ok(())
}
