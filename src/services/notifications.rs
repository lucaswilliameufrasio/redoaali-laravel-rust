use laravel::db;
use laravel::http::client::{self, Error as ClientError};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::services::Notifications;

pub const DONOR_TEMPLATE: &str = "redoaali.reservation-donor";
pub const BENEFICIARY_TEMPLATE: &str = "redoaali.reservation-beneficiary";
pub const DIGEST_TEMPLATE: &str = "redoaali.admin-digest";

pub struct Email {
    pub to: String,
    pub template: &'static str,
    pub idempotency_key: String,
    pub data: Value,
}

pub enum Delivery {
    Log,
    Queued { delivery_id: String },
}

pub enum Failure {
    Transient(String),
    Permanent(String),
}

impl Failure {
    pub fn message(&self) -> &str {
        match self {
            Self::Transient(message) | Self::Permanent(message) => message,
        }
    }
}

#[derive(db::FromRow)]
struct Beneficiary {
    name: String,
    email: String,
    items: String,
    places: String,
    donors: String,
    pickup_from: String,
    pickup_until: String,
    instructions: String,
}

#[derive(db::FromRow)]
struct Donor {
    donor_id: i64,
    donor_name: String,
    donor_email: String,
    beneficiary_name: String,
    items: String,
    places: String,
    pickup_from: String,
    pickup_until: String,
    instructions: String,
}

#[derive(Deserialize)]
struct Ack {
    delivery_id: String,
}

pub async fn for_reservation(id: i64) -> laravel::Result<Vec<Email>> {
    let beneficiary = db::query!(
        "SELECT u.business_name AS name, u.email,
                string_agg(i.name_product || ' — ' || i.amount || ' un.', '; ' ORDER BY i.id) AS items,
                string_agg(DISTINCT i.name_place || ' — ' || i.address, ' | ') AS places,
                string_agg(DISTINCT d.business_name, ', ') AS donors,
                to_char(min(i.pickup_from) AT TIME ZONE 'America/Santarem', 'DD/MM/YYYY HH24:MI') AS pickup_from,
                to_char(max(i.pickup_until) AT TIME ZONE 'America/Santarem', 'DD/MM/YYYY HH24:MI') AS pickup_until,
                max(i.pickup_instructions) AS instructions
         FROM produtos_reserva i
         JOIN reservas r ON r.id = i.reserva_id
         JOIN users u ON u.id = r.user_id
         JOIN users d ON d.id = i.donor_id
         WHERE i.reserva_id = {id}
         GROUP BY u.business_name, u.email"
    )
    .select_one_as::<Beneficiary>()
    .await?
    .or_abort(404)?;

    let donors = db::query!(
        "SELECT d.id AS donor_id, d.business_name AS donor_name, d.email AS donor_email,
                u.business_name AS beneficiary_name,
                string_agg(i.name_product || ' — ' || i.amount || ' un.', '; ' ORDER BY i.id) AS items,
                string_agg(DISTINCT i.name_place || ' — ' || i.address, ' | ') AS places,
                to_char(min(i.pickup_from) AT TIME ZONE 'America/Santarem', 'DD/MM/YYYY HH24:MI') AS pickup_from,
                to_char(max(i.pickup_until) AT TIME ZONE 'America/Santarem', 'DD/MM/YYYY HH24:MI') AS pickup_until,
                max(i.pickup_instructions) AS instructions
         FROM produtos_reserva i
         JOIN reservas r ON r.id = i.reserva_id
         JOIN users u ON u.id = r.user_id
         JOIN users d ON d.id = i.donor_id
         WHERE i.reserva_id = {id}
         GROUP BY d.id, d.business_name, d.email, u.business_name
         ORDER BY d.id"
    )
    .select_as::<Donor>()
    .await?;

    let mut messages = Vec::with_capacity(donors.len() + 1);
    for donor in donors {
        messages.push(Email {
            to: donor.donor_email,
            template: DONOR_TEMPLATE,
            idempotency_key: format!("redoaali-reservation-{id}-donor-{}", donor.donor_id),
            data: json!({
                "donor_name": donor.donor_name,
                "beneficiary_name": donor.beneficiary_name,
                "reservation_id": id.to_string(),
                "items": donor.items,
                "pickup_window": window(&donor.pickup_from, &donor.pickup_until),
                "pickup_place": donor.places,
                "pickup_instructions": donor.instructions,
            }),
        });
    }
    messages.push(Email {
        to: beneficiary.email,
        template: BENEFICIARY_TEMPLATE,
        idempotency_key: format!("redoaali-reservation-{id}-beneficiary"),
        data: json!({
            "beneficiary_name": beneficiary.name,
            "donor_name": beneficiary.donors,
            "reservation_id": id.to_string(),
            "items": beneficiary.items,
            "pickup_window": window(&beneficiary.pickup_from, &beneficiary.pickup_until),
            "pickup_place": beneficiary.places,
            "pickup_instructions": beneficiary.instructions,
        }),
    });
    Ok(messages)
}

pub fn digest(admin: &str, week_start: &str, reservations: i64) -> Email {
    Email {
        to: admin.to_owned(),
        template: DIGEST_TEMPLATE,
        idempotency_key: format!("redoaali-digest-{week_start}"),
        data: json!({
            "week_start": week_start,
            "reservations": reservations,
        }),
    }
}

pub async fn send(settings: &Notifications, email: &Email) -> Result<Delivery, Failure> {
    match settings.driver.as_str() {
        "log" => {
            tracing::info!(
                template = email.template,
                idempotency_key = %email.idempotency_key,
                "RedoaAli notification logged"
            );
            Ok(Delivery::Log)
        }
        "sabia" => send_sabia(settings, email).await,
        other => Err(Failure::Permanent(format!("Unsupported notification driver: {other}"))),
    }
}

async fn send_sabia(settings: &Notifications, email: &Email) -> Result<Delivery, Failure> {
    let Some(api_key) = settings.api_key.as_deref().filter(|key| !key.is_empty()) else {
        return Err(Failure::Permanent(
            "REDOAALI_SABIA_API_KEY is required for the sabia driver".into(),
        ));
    };
    let url = format!("{}/v1/messages", settings.url.trim_end_matches('/'));
    let response = client::post(url)
        .token(api_key)
        .header("idempotency-key", email.idempotency_key.as_str())
        .timeout(10.seconds())
        .json(json!({
            "channel": "email",
            "to": email.to,
            "template": email.template,
            "locale": "pt-BR",
            "message_type": "transactional",
            "data": email.data,
        }))
        .await;

    match response {
        Ok(response) if response.status() == 202 => {
            let ack: Ack = response
                .json()
                .map_err(|error| Failure::Permanent(format!("Sabiá response: {error}")))?;
            Ok(Delivery::Queued {
                delivery_id: ack.delivery_id,
            })
        }
        Ok(response) if response.status() == 429 || response.server_error() => {
            Err(Failure::Transient(format!("Sabiá {}", response.status())))
        }
        Ok(response) => {
            let detail: String = response.text().chars().take(200).collect();
            Err(Failure::Permanent(format!("Sabiá {}: {detail}", response.status())))
        }
        Err(ClientError::Connection(error)) => Err(Failure::Transient(format!("Sabiá connection: {error}"))),
        Err(error) => Err(Failure::Permanent(format!("Sabiá request: {error}"))),
    }
}

fn window(from: &str, until: &str) -> String {
    format!("{from} até {until}")
}
