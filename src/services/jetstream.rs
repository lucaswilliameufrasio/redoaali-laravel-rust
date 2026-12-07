use std::fmt::Display;
use std::time::Duration;

use async_nats::jetstream::consumer::{AckPolicy, PullConsumer, pull};
use async_nats::jetstream::stream::{self, DiscardPolicy, RawMessageErrorKind, RetentionPolicy, StorageType};
use async_nats::{ConnectOptions, HeaderMap, jetstream};
use futures_util::StreamExt;
use laravel::db;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::audit;
use crate::config::services::{AdminSeed, Nats, Notifications};
use crate::services::notifications::{self, Delivery, Failure};

const JOBS: &str = "REDOAALI_JOBS";
const EVENTS: &str = "REDOAALI_EVENTS";
const ADVISORIES: &str = "REDOAALI_ADVISORIES";
const WORKER: &str = "redoaali-jobs";
const DEAD_LETTER_WORKER: &str = "redoaali-dead-letter";
const MAX_DELIVERY_SUBJECT: &str = "$JS.EVENT.ADVISORY.CONSUMER.MAX_DELIVERIES.REDOAALI_JOBS.redoaali-jobs";
const RESERVATION_CREATED: &str = "redoaali.reservation.created";
const ADMIN_DIGEST: &str = "redoaali.jobs.admin-digest";
const DEAD_LETTER: &str = "redoaali.jobs.dead-letter";
const MSG_ID: &str = "Nats-Msg-Id";
const TIMEOUT: Duration = Duration::from_secs(3);

pub struct Broker {
    context: jetstream::Context,
}

#[derive(Debug, Default)]
pub struct RelayReport {
    pub published: usize,
    pub duplicates: usize,
}

#[derive(db::FromRow)]
struct OutboxRow {
    event_id: String,
    event_type: String,
    payload: String,
    created_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct Event {
    pub event_id: String,
    pub event_type: String,
    pub payload: Value,
    pub created_at: String,
}

#[derive(Deserialize)]
struct MaxDelivery {
    stream_seq: u64,
    deliveries: u64,
}

impl Broker {
    pub async fn connect(settings: &Nats) -> laravel::Result<Self> {
        let (Some(user), Some(password)) = (&settings.user, &settings.password) else {
            return Err(laravel::Error::msg(
                "Defina REDOAALI_NATS_USER e REDOAALI_NATS_PASSWORD para acessar o JetStream.",
            ));
        };
        let client = ConnectOptions::with_user_and_password(user.clone(), password.clone())
            .connection_timeout(TIMEOUT)
            .connect(&settings.url)
            .await
            .map_err(|_| laravel::Error::msg("Falha ao conectar ao NATS; verifique a URL e as credenciais."))?;
        let mut context = jetstream::new(client);
        context.set_timeout(TIMEOUT);
        Ok(Self { context })
    }

    pub async fn provision(&self) -> laravel::Result<()> {
        self.stream(ADVISORIES, &[MAX_DELIVERY_SUBJECT], RetentionPolicy::WorkQueue)
            .await?;
        self.stream(
            EVENTS,
            &["redoaali.product.updated", "redoaali.audit.*", DEAD_LETTER],
            RetentionPolicy::Limits,
        )
        .await?;
        self.stream(JOBS, &[RESERVATION_CREATED, ADMIN_DIGEST], RetentionPolicy::WorkQueue)
            .await?;
        self.context
            .get_stream(JOBS)
            .await
            .map_err(broker_error)?
            .get_or_create_consumer(
                WORKER,
                pull::Config {
                    durable_name: Some(WORKER.into()),
                    ack_policy: AckPolicy::Explicit,
                    max_deliver: 5,
                    backoff: [10, 30, 120, 300, 600].map(Duration::from_secs).to_vec(),
                    max_ack_pending: 32,
                    ..Default::default()
                },
            )
            .await
            .map_err(broker_error)?;
        self.context
            .get_stream(ADVISORIES)
            .await
            .map_err(broker_error)?
            .get_or_create_consumer(
                DEAD_LETTER_WORKER,
                pull::Config {
                    durable_name: Some(DEAD_LETTER_WORKER.into()),
                    ack_policy: AckPolicy::Explicit,
                    ack_wait: Duration::from_secs(30),
                    max_ack_pending: 32,
                    ..Default::default()
                },
            )
            .await
            .map_err(broker_error)?;
        Ok(())
    }

    async fn stream(&self, name: &str, subjects: &[&str], retention: RetentionPolicy) -> laravel::Result<()> {
        self.context
            .create_or_update_stream(stream::Config {
                name: name.into(),
                subjects: subjects.iter().map(|subject| (*subject).into()).collect(),
                storage: StorageType::File,
                retention,
                duplicate_window: Duration::from_secs(24 * 60 * 60),
                discard: DiscardPolicy::New,
                ..Default::default()
            })
            .await
            .map_err(broker_error)?;
        Ok(())
    }

    pub async fn relay(&self) -> laravel::Result<RelayReport> {
        let mut report = RelayReport::default();
        for _ in 0..32 {
            let delivered = db::transaction(async |_| {
                db::query!("SET LOCAL statement_timeout = '5s'").statement().await?;
                let row = db::query!(
                    "SELECT event_id::text, event_type, payload::text, created_at::text
                     FROM outbox WHERE published_at IS NULL ORDER BY created_at, event_id
                     LIMIT 1 FOR UPDATE SKIP LOCKED"
                )
                .select_one_as::<OutboxRow>()
                .await?;
                let Some(row) = row else {
                    return Ok(None);
                };
                let duplicate = self.publish(&row).await?;
                db::query!("UPDATE outbox SET published_at = now() WHERE event_id = CAST({row.event_id} AS uuid)")
                    .update()
                    .await?;
                Ok(Some(duplicate))
            })
            .await?;
            match delivered {
                Some(true) => report.duplicates += 1,
                Some(false) => report.published += 1,
                None => break,
            }
        }
        Ok(report)
    }

    async fn publish(&self, row: &OutboxRow) -> laravel::Result<bool> {
        let mut headers = HeaderMap::new();
        headers.insert(MSG_ID, row.event_id.as_str());
        let event = Event {
            event_id: row.event_id.clone(),
            event_type: row.event_type.clone(),
            payload: serde_json::from_str(&row.payload).map_err(broker_error)?,
            created_at: row.created_at.clone(),
        };
        let payload = serde_json::to_vec(&event).map_err(broker_error)?;
        let ack = tokio::time::timeout(TIMEOUT, async {
            self.context
                .publish_with_headers(row.event_type.clone(), headers, payload.into())
                .await?
                .await
        })
        .await
        .map_err(broker_error)?
        .map_err(broker_error)?;
        Ok(ack.duplicate)
    }

    pub async fn work(&self) -> laravel::Result<usize> {
        let settings = {
            let config = laravel::config();
            let section = config.section::<Notifications>();
            Notifications {
                driver: section.driver.clone(),
                url: section.url.clone(),
                api_key: section.api_key.clone(),
            }
        };
        if !matches!(settings.driver.as_str(), "log" | "sabia") {
            return Err(laravel::Error::msg(format!(
                "Unsupported notification driver: {}",
                settings.driver
            )));
        }
        if settings.driver == "sabia" && settings.api_key.as_deref().unwrap_or_default().is_empty() {
            return Err(laravel::Error::msg(
                "REDOAALI_SABIA_API_KEY is required for the sabia driver",
            ));
        }
        let admin_email = {
            let config = laravel::config();
            config.section::<AdminSeed>().email.clone()
        };
        let (stream, consumer) = self.consumer(JOBS, WORKER).await?;
        let (_, dead_letters) = self.consumer(ADVISORIES, DEAD_LETTER_WORKER).await?;
        let mut messages = consumer
            .fetch()
            .max_messages(16)
            .expires(Duration::from_secs(1))
            .messages()
            .await
            .map_err(broker_error)?;
        let mut handled = 0;
        while let Some(message) = messages.next().await {
            let message = message.map_err(broker_error)?;
            match record_job(&message, &settings, admin_email.as_deref()).await {
                Ok(added) => {
                    message.double_ack().await.map_err(broker_error)?;
                    handled += usize::from(added);
                }
                Err(error) => {
                    let info = message.info().map_err(broker_error)?;
                    tracing::warn!(sequence = info.stream_sequence, attempts = info.delivered,
                                   error = %error, "Job left unacknowledged for JetStream retry");
                }
            }
        }
        let mut advisories = dead_letters
            .fetch()
            .max_messages(16)
            .expires(Duration::from_secs(1))
            .messages()
            .await
            .map_err(broker_error)?;
        while let Some(message) = advisories.next().await {
            let message = message.map_err(broker_error)?;
            self.dead_letter(&stream, &message).await?;
            message.double_ack().await.map_err(broker_error)?;
        }
        Ok(handled)
    }

    async fn consumer(&self, stream: &str, name: &str) -> laravel::Result<(stream::Stream, PullConsumer)> {
        let stream = self.context.get_stream(stream).await.map_err(broker_error)?;
        let consumer = stream.get_consumer(name).await.map_err(broker_error)?;
        Ok((stream, consumer))
    }

    async fn dead_letter(&self, stream: &stream::Stream, message: &jetstream::Message) -> laravel::Result<()> {
        let terminal: MaxDelivery = serde_json::from_slice(&message.payload).map_err(broker_error)?;
        let sequence = i64::try_from(terminal.stream_seq).map_err(broker_error)?;
        let original = match stream.get_raw_message(terminal.stream_seq).await {
            Ok(original) => original,
            Err(error) if error.kind() == RawMessageErrorKind::NoMessageFound => return Ok(()),
            Err(error) => return Err(broker_error(error)),
        };
        db::transaction(async |_| {
            let inserted = db::query!(
                "INSERT INTO dead_letter_receipts (stream_sequence) VALUES ({sequence}) ON CONFLICT DO NOTHING"
            )
            .insert()
            .await?
            .rows_affected();
            if inserted > 0 {
                let body = String::from_utf8_lossy(&original.payload);
                audit::event(
                    DEAD_LETTER,
                    &json!({
                        "stream_sequence": sequence,
                        "delivery_attempts": terminal.deliveries,
                        "subject": original.subject.as_str(),
                        "body": body
                    }),
                )
                .await?;
            }
            Ok(())
        })
        .await?;
        stream.delete_message(terminal.stream_seq).await.map_err(broker_error)?;
        tracing::warn!(sequence, "JetStream job exhausted delivery attempts");
        Ok(())
    }
}

async fn record_job(
    message: &jetstream::Message,
    settings: &Notifications,
    admin_email: Option<&str>,
) -> laravel::Result<bool> {
    let event: Event = serde_json::from_slice(&message.payload).map_err(broker_error)?;
    let key = Uuid::parse_str(&event.event_id).map_err(broker_error)?.to_string();
    let (RESERVATION_CREATED | ADMIN_DIGEST) = event.event_type.as_str() else {
        return Err(laravel::Error::msg("Unknown job type"));
    };
    if message.subject.as_str() != event.event_type
        || message
            .headers
            .as_ref()
            .and_then(|headers| headers.get(MSG_ID))
            .map(|value| value.as_str())
            != Some(key.as_str())
    {
        return Err(laravel::Error::msg(
            "Job subject or message ID does not match its envelope",
        ));
    }
    handle_event(&event, settings, admin_email).await
}

pub async fn handle_event(event: &Event, settings: &Notifications, admin_email: Option<&str>) -> laravel::Result<bool> {
    if receipt_exists(&event.event_id).await? {
        return Ok(false);
    }

    let messages = match event.event_type.as_str() {
        RESERVATION_CREATED => {
            let id = event
                .payload
                .get("reservation_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| laravel::Error::msg("reservation.created without reservation_id"))?;
            notifications::for_reservation(id).await?
        }
        ADMIN_DIGEST => {
            let week = event
                .payload
                .get("week_start")
                .and_then(Value::as_str)
                .ok_or_else(|| laravel::Error::msg("admin-digest without week_start"))?;
            let reservations = event
                .payload
                .get("reservations")
                .and_then(Value::as_i64)
                .unwrap_or_default();
            let Some(admin) = admin_email else {
                return Err(laravel::Error::msg(
                    "REDOAALI_ADMIN_EMAIL is required for the admin digest",
                ));
            };
            vec![notifications::digest(admin, week, reservations)]
        }
        _ => return Err(laravel::Error::msg("Unknown job type")),
    };

    let mut status = "logged";
    let mut delivery_id: Option<String> = None;
    let mut error: Option<String> = None;
    for message in &messages {
        match notifications::send(settings, message).await {
            Ok(Delivery::Log) => {}
            Ok(Delivery::Queued { delivery_id: id }) => {
                status = "sent";
                delivery_id = Some(id);
            }
            Err(Failure::Permanent(message)) => {
                status = "failed";
                error = Some(message);
                break;
            }
            Err(Failure::Transient(message)) => return Err(laravel::Error::msg(message)),
        }
    }

    insert_receipt(event, status, error.as_deref(), delivery_id.as_deref()).await?;
    if status == "failed" {
        tracing::error!(
            event_id = %event.event_id,
            error = error.as_deref().unwrap_or_default(),
            "Notification failed permanently"
        );
    } else {
        tracing::info!(event_id = %event.event_id, status, "Notification processed");
    }
    Ok(true)
}

async fn receipt_exists(event_id: &str) -> laravel::Result<bool> {
    let present = db::query!("SELECT 1 AS present FROM job_receipts WHERE event_id = CAST({event_id} AS uuid)")
        .scalar::<i32>()
        .await?;
    Ok(present == Some(1))
}

async fn insert_receipt(
    event: &Event,
    status: &str,
    error: Option<&str>,
    delivery_id: Option<&str>,
) -> laravel::Result<()> {
    let event_id = event.event_id.as_str();
    let event_type = event.event_type.as_str();
    let payload = event.payload.to_string();
    db::query!(
        "INSERT INTO job_receipts (event_id, event_type, payload, status, error, delivery_id)
         VALUES (CAST({event_id} AS uuid), {event_type}, CAST({payload} AS jsonb), {status}, {error}, {delivery_id})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    Ok(())
}

fn broker_error(error: impl Display) -> laravel::Error {
    laravel::Error::msg(format!("JetStream: {error}"))
}
