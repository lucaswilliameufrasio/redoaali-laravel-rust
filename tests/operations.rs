mod support;

use app::actions::operations;
use app::config::services::Operations;
use app::models::user::ADMIN;
use laravel::db;
use laravel::http::client;
use laravel::testing::prelude::*;

use support::account;

const TOKEN: &str = "metrics-test-token";

fn with_metrics() -> Application {
    app::testing::configure()
        .with_env("REDOAALI_METRICS_TOKEN", TOKEN)
        .with_env("REDOAALI_NATS_URL", "nats://127.0.0.1:1")
        .create()
}

fn without_metrics() -> Application {
    app::testing::configure()
        .with_env("REDOAALI_METRICS_TOKEN", "")
        .create()
}

fn alerting() -> Operations {
    Operations {
        metrics_token: None,
        alert_url: Some("https://alerts.example/t/redoaali-ops".into()),
        alert_token: Some("tk_test".into()),
    }
}

async fn failed_notification() -> laravel::Result<()> {
    let event_id = laravel::str::uuid().to_string();
    db::query!(
        "INSERT INTO notification_receipts (event_id, idempotency_key, template, status, error, created_at)
         VALUES (CAST({event_id} AS uuid), 'redoaali-reservation-1-beneficiary',
                 'redoaali.reservation-beneficiary', 'failed', 'Sabiá 404', statement_timestamp())"
    )
    .insert()
    .await?;
    Ok(())
}

#[laravel::test(app = without_metrics)]
async fn metrics_stay_hidden_without_a_configured_token(app: Application) {
    app.get("/api/metrics").await.assert_not_found();
}

#[laravel::test(app = with_metrics)]
async fn metrics_require_the_token_and_report_the_outbox(app: Application) -> laravel::Result<()> {
    app.get("/api/metrics").await.assert_unauthorized();
    app.get("/api/metrics")
        .token("wrong-token-value-xx")
        .await
        .assert_unauthorized();

    db::query!("INSERT INTO outbox (event_type, payload) VALUES ('redoaali.reservation.created', '{{}}')")
        .insert()
        .await?;
    failed_notification().await?;
    app.get("/api/metrics")
        .token(TOKEN)
        .await
        .assert_ok()
        .assert_see("redoaali_outbox_pending 1")
        .assert_see("redoaali_notifications_total{status=\"failed\"} 1")
        .assert_see("redoaali_dead_letters_total 0")
        .assert_see("redoaali_jetstream_up 0");
    Ok(())
}

#[laravel::test]
async fn admin_overview_shows_delivery_health(app: Application) -> laravel::Result<()> {
    let admin = account(ADMIN, "admin", true).await?;
    failed_notification().await?;
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin")
        .equals("health.notifications_failed_24h", 1)
        .equals("health.outbox_pending", 0);
    Ok(())
}

#[laravel::test]
async fn monitor_alerts_each_dead_letter_and_failure_once(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("alerts.example/*", 200);
    db::query!("INSERT INTO dead_letter_receipts (stream_sequence) VALUES (41), (42)")
        .insert()
        .await?;
    failed_notification().await?;

    assert_eq!(operations::monitor(&alerting()).await?, 2);
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.url() == "https://alerts.example/t/redoaali-ops"
            && request.header("title") == Some("RedoaAli: job em dead letter")
            && request.header("authorization") == Some("Bearer tk_test")
            && String::from_utf8_lossy(request.body()).contains("2 job(s)")
    });
    http.assert_sent(|request| request.header("title") == Some("RedoaAli: notificacao com falha permanente"));

    assert_eq!(operations::monitor(&alerting()).await?, 0);
    failed_notification().await?;
    assert_eq!(operations::monitor(&alerting()).await?, 1);
    Ok(())
}

#[laravel::test]
async fn monitor_keeps_the_alert_pending_when_the_topic_fails(_app: Application) -> laravel::Result<()> {
    failed_notification().await?;
    {
        let _http = client::fake().with("alerts.example/*", 503);
        assert!(operations::monitor(&alerting()).await.is_err());
    }
    let http = client::fake().with("alerts.example/*", 200);
    assert_eq!(operations::monitor(&alerting()).await?, 1);
    http.assert_sent_count(1);
    Ok(())
}

#[laravel::test]
async fn monitor_alerts_a_stalled_outbox_and_waits_before_repeating(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("alerts.example/*", 200);
    db::query!(
        "INSERT INTO outbox (event_type, payload, created_at)
         VALUES ('redoaali.reservation.created', '{{}}', statement_timestamp() - interval '10 minutes')"
    )
    .insert()
    .await?;

    assert_eq!(operations::monitor(&alerting()).await?, 1);
    http.assert_sent(|request| request.header("title") == Some("RedoaAli: outbox parado"));
    assert_eq!(operations::monitor(&alerting()).await?, 0);
    Ok(())
}
