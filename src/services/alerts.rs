use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use laravel::http::client;
use laravel::prelude::*;
use serde_json::json;

use crate::config::services::{Notifications, Operations};

pub const ALERT_TEMPLATE: &str = "redoaali.ops-alert";

pub struct Alert {
    pub title: &'static str,
    pub body: String,
}

/// Publish an operator alert through the Sabiá gateway. Discord and Telegram are
/// selected by `REDOAALI_ALERT_CHANNEL`; without a channel the alert only reaches
/// the error log.
pub async fn send(settings: &Operations, notifications: &Notifications, alert: &Alert) -> laravel::Result<()> {
    tracing::error!(title = alert.title, body = %alert.body, "RedoaAli operator alert");

    let Some(channel) = settings.alert_channel.as_deref().filter(|channel| !channel.is_empty()) else {
        return Ok(());
    };
    if !matches!(channel, "discord" | "telegram") {
        return Err(laravel::Error::msg(
            "REDOAALI_ALERT_CHANNEL must be discord or telegram",
        ));
    }
    let Some(api_key) = notifications.api_key.as_deref().filter(|key| !key.is_empty()) else {
        return Err(laravel::Error::msg(
            "REDOAALI_SABIA_API_KEY is required to send operator alerts",
        ));
    };

    let url = format!("{}/v1/messages", notifications.url.trim_end_matches('/'));
    let response = client::post(url)
        .token(api_key)
        .header("idempotency-key", idempotency_key(alert))
        .timeout(10.seconds())
        .json(json!({
            "channel": channel,
            "template": ALERT_TEMPLATE,
            "locale": "pt-BR",
            "message_type": "transactional",
            "data": {
                "title": alert.title,
                "text": alert.body,
            },
        }))
        .await
        .map_err(|error| laravel::Error::msg(format!("Sabiá alert: {error}")))?;
    if response.status() != 202 {
        return Err(laravel::Error::msg(format!(
            "Sabiá alert answered {}",
            response.status()
        )));
    }
    Ok(())
}

fn idempotency_key(alert: &Alert) -> String {
    let mut hasher = DefaultHasher::new();
    alert.title.hash(&mut hasher);
    alert.body.hash(&mut hasher);
    format!("redoaali-alert-{:016x}", hasher.finish())
}
