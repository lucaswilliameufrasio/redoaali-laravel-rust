use std::fmt::Write;

use laravel::db;
use laravel::prelude::*;
use serde::Serialize;

use crate::config::services::{Notifications, Operations};
use crate::services::alerts::{self, Alert};
use crate::services::jetstream::QueueStats;

const OUTBOX_LAG_SECONDS: i64 = 5 * 60;
const OUTBOX_REALERT: &str = "30 minutes";

#[derive(db::FromRow, Serialize)]
pub struct Health {
    pub outbox_pending: i64,
    pub outbox_oldest_seconds: i64,
    pub notifications_failed_24h: i64,
    pub dead_letters_24h: i64,
}

#[derive(db::FromRow)]
struct Totals {
    notifications_sent: i64,
    notifications_logged: i64,
    notifications_failed: i64,
    dead_letters: i64,
}

pub async fn health() -> laravel::Result<Health> {
    db::query!(
        "SELECT
            (SELECT count(*) FROM outbox WHERE published_at IS NULL) AS outbox_pending,
            COALESCE((SELECT extract(epoch FROM statement_timestamp() - min(created_at))::bigint
                      FROM outbox WHERE published_at IS NULL), 0) AS outbox_oldest_seconds,
            (SELECT count(*) FROM notification_receipts
             WHERE status = 'failed' AND created_at >= statement_timestamp() - interval '24 hours')
                AS notifications_failed_24h,
            (SELECT count(*) FROM dead_letter_receipts
             WHERE created_at >= statement_timestamp() - interval '24 hours') AS dead_letters_24h"
    )
    .select_one_as::<Health>()
    .await?
    .or_abort(500)
}

/// Prometheus text exposition of the outbox, notification and queue state.
pub async fn metrics(queue: Option<QueueStats>) -> laravel::Result<String> {
    let health = health().await?;
    let totals = db::query!(
        "SELECT
            count(*) FILTER (WHERE status = 'sent') AS notifications_sent,
            count(*) FILTER (WHERE status = 'logged') AS notifications_logged,
            count(*) FILTER (WHERE status = 'failed') AS notifications_failed,
            (SELECT count(*) FROM dead_letter_receipts) AS dead_letters
         FROM notification_receipts"
    )
    .select_one_as::<Totals>()
    .await?
    .or_abort(500)?;

    let mut out = String::new();
    let mut metric = |name: &str, kind: &str, help: &str, samples: &[(&str, i64)]| {
        let _ = writeln!(out, "# HELP {name} {help}\n# TYPE {name} {kind}");
        for (labels, value) in samples {
            let _ = writeln!(out, "{name}{labels} {value}");
        }
    };
    metric(
        "redoaali_outbox_pending",
        "gauge",
        "Outbox events not yet published to JetStream.",
        &[("", health.outbox_pending)],
    );
    metric(
        "redoaali_outbox_oldest_pending_seconds",
        "gauge",
        "Age of the oldest unpublished outbox event.",
        &[("", health.outbox_oldest_seconds)],
    );
    metric(
        "redoaali_notifications_total",
        "counter",
        "Notification receipts per recipient, by status.",
        &[
            ("{status=\"sent\"}", totals.notifications_sent),
            ("{status=\"logged\"}", totals.notifications_logged),
            ("{status=\"failed\"}", totals.notifications_failed),
        ],
    );
    metric(
        "redoaali_dead_letters_total",
        "counter",
        "Jobs that exhausted their JetStream deliveries.",
        &[("", totals.dead_letters)],
    );
    metric(
        "redoaali_jetstream_up",
        "gauge",
        "Whether JetStream answered this scrape.",
        &[("", i64::from(queue.is_some()))],
    );
    if let Some(queue) = queue {
        metric(
            "redoaali_jobs_pending",
            "gauge",
            "Jobs waiting for the worker.",
            &[("", queue.pending)],
        );
        metric(
            "redoaali_jobs_ack_pending",
            "gauge",
            "Jobs delivered and not yet acknowledged.",
            &[("", queue.ack_pending)],
        );
        metric(
            "redoaali_jobs_redelivered",
            "gauge",
            "Jobs currently being redelivered.",
            &[("", queue.redelivered)],
        );
        metric(
            "redoaali_dead_letter_advisories_pending",
            "gauge",
            "Exhausted-delivery advisories waiting for the worker.",
            &[("", queue.advisories_pending)],
        );
    }
    Ok(out)
}

/// Raise an alert for new dead letters, new permanent notification failures and a stalled outbox.
pub async fn monitor(settings: &Operations, notifications: &Notifications) -> laravel::Result<usize> {
    let mut raised = 0;

    let dead_letters = db::transaction(async |_| {
        let count = db::query!(
            "WITH marked AS (
                UPDATE dead_letter_receipts SET alerted_at = now() WHERE alerted_at IS NULL RETURNING 1
             ) SELECT count(*) FROM marked"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
        if count > 0 {
            alerts::send(
                settings,
                notifications,
                &Alert {
                    title: "RedoaAli: job em dead letter",
                    body: format!(
                        "{count} job(s) esgotaram as entregas no JetStream. \
                         Consulte o evento redoaali.jobs.dead-letter no audit_log."
                    ),
                },
            )
            .await?;
        }
        Ok(count > 0)
    })
    .await?;
    raised += usize::from(dead_letters);

    let failures = db::transaction(async |_| {
        let count = db::query!(
            "WITH marked AS (
                UPDATE notification_receipts SET alerted_at = now()
                WHERE status = 'failed' AND alerted_at IS NULL RETURNING 1
             ) SELECT count(*) FROM marked"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
        if count > 0 {
            alerts::send(
                settings,
                notifications,
                &Alert {
                    title: "RedoaAli: notificacao com falha permanente",
                    body: format!(
                        "{count} notificação(ões) foram recusadas pelo gateway. \
                         Corrija a configuração e rode redoaali:notifications-retry."
                    ),
                },
            )
            .await?;
        }
        Ok(count > 0)
    })
    .await?;
    raised += usize::from(failures);

    let health = health().await?;
    if health.outbox_oldest_seconds > OUTBOX_LAG_SECONDS {
        let stalled = db::transaction(async |_| {
            let due = db::query!(
                "INSERT INTO ops_alerts (kind, alerted_at) VALUES ('outbox_lag', now())
                 ON CONFLICT (kind) DO UPDATE SET alerted_at = EXCLUDED.alerted_at
                 WHERE ops_alerts.alerted_at <= statement_timestamp() - CAST({OUTBOX_REALERT} AS interval)"
            )
            .insert()
            .await?
            .rows_affected()
                > 0;
            if due {
                alerts::send(
                    settings,
                    notifications,
                    &Alert {
                        title: "RedoaAli: outbox parado",
                        body: format!(
                            "{} evento(s) aguardam publicação há {} min. Verifique redoaali:relay e o NATS.",
                            health.outbox_pending,
                            health.outbox_oldest_seconds / 60
                        ),
                    },
                )
                .await?;
            }
            Ok(due)
        })
        .await?;
        raised += usize::from(stalled);
    }
    Ok(raised)
}
