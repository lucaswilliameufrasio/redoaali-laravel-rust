mod support;

use app::actions::reservations::reserve;
use app::config::services::Notifications;
use app::models::user::{BENEFICIARY, DONOR};
use app::services::jetstream::{Event, handle_event};
use app::services::notifications::{self, Delivery, Failure};
use laravel::db;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

use support::{account, address, offer};

fn settings() -> Notifications {
    Notifications {
        driver: "sabia".into(),
        url: "https://sabiah.example".into(),
        api_key: Some("sb_test".into()),
    }
}

async fn reservation() -> laravel::Result<(i64, String, String)> {
    let donor = account(DONOR, "donor", true).await?;
    let member = account(BENEFICIARY, "member", true).await?;
    let product = offer(&donor, address(&donor).await?, "Banana", 3, 0).await?;
    db::query!(
        "INSERT INTO cart_items (user_id, produto_id, amount, name_product)
         SELECT {member.id}, id, 1, name_product FROM produtos WHERE id = {product}"
    )
    .insert()
    .await?;
    let id = reserve(member.id, laravel::str::uuid()).await?;
    Ok((id, donor.email, member.email))
}

fn event(event_type: &str, payload: serde_json::Value) -> Event {
    Event {
        event_id: laravel::str::uuid().to_string(),
        event_type: event_type.into(),
        payload,
        created_at: "2026-12-07T00:00:00Z".into(),
    }
}

#[derive(db::FromRow)]
struct Receipt {
    status: String,
    error: Option<String>,
    delivery_id: Option<String>,
}

#[laravel::test]
async fn reservation_messages_target_the_donor_and_the_beneficiary(_app: Application) -> laravel::Result<()> {
    let (id, donor_email, member_email) = reservation().await?;
    let messages = notifications::for_reservation(id).await?;
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].to, donor_email);
    assert_eq!(messages[0].template, notifications::DONOR_TEMPLATE);
    assert!(
        messages[0]
            .idempotency_key
            .starts_with(&format!("redoaali-reservation-{id}-donor-"))
    );
    assert_eq!(messages[1].to, member_email);
    assert_eq!(messages[1].template, notifications::BENEFICIARY_TEMPLATE);
    assert_eq!(
        messages[1].idempotency_key,
        format!("redoaali-reservation-{id}-beneficiary")
    );
    let reservation_id = id.to_string();
    assert_eq!(
        messages[1].data["reservation_id"].as_str(),
        Some(reservation_id.as_str())
    );
    assert_eq!(messages[1].data["items"], "Banana — 1 un.");
    Ok(())
}

#[laravel::test]
async fn sabia_adapter_sends_the_contract_and_keeps_the_idempotency_key(_app: Application) -> laravel::Result<()> {
    let (id, _, _) = reservation().await?;
    let messages = notifications::for_reservation(id).await?;
    let http = client::fake().with(
        "sabiah.example/v1/messages",
        client::response()
            .status(202)
            .json(json!({ "delivery_id": "del-1", "status": "queued" })),
    );

    let delivery = match notifications::send(&settings(), &messages[0]).await {
        Ok(delivery) => delivery,
        Err(error) => return Err(laravel::Error::msg(error.message())),
    };
    assert!(matches!(delivery, Delivery::Queued { delivery_id } if delivery_id == "del-1"));
    let reservation_id = id.to_string();
    http.assert_sent(|request| {
        request.url() == "https://sabiah.example/v1/messages"
            && request.method() == laravel::http::Method::POST
            && request.has_header("idempotency-key", &messages[0].idempotency_key)
            && request.header("authorization") == Some("Bearer sb_test")
            && request.data()["channel"] == "email"
            && request.data()["template"] == notifications::DONOR_TEMPLATE
            && request.data()["data"]["reservation_id"].as_str() == Some(reservation_id.as_str())
    });
    Ok(())
}

#[laravel::test]
async fn sabia_classifies_permanent_and_transient_failures(_app: Application) -> laravel::Result<()> {
    let (id, _, _) = reservation().await?;
    let messages = notifications::for_reservation(id).await?;

    {
        let _http = client::fake().with(
            "sabiah.example/*",
            client::response()
                .status(422)
                .json(json!({ "error_code": "TEMPLATE_RENDER_FAILED" })),
        );
        assert!(matches!(
            notifications::send(&settings(), &messages[0]).await,
            Err(Failure::Permanent(_))
        ));
    }
    {
        let _http = client::fake().with("sabiah.example/*", 503);
        assert!(matches!(
            notifications::send(&settings(), &messages[0]).await,
            Err(Failure::Transient(_))
        ));
    }
    {
        let _http = client::fake().with("sabiah.example/*", client::failed_connection());
        assert!(matches!(
            notifications::send(&settings(), &messages[0]).await,
            Err(Failure::Transient(_))
        ));
    }
    Ok(())
}

#[laravel::test]
async fn job_receipt_records_sent_and_is_idempotent(_app: Application) -> laravel::Result<()> {
    let (id, _, _) = reservation().await?;
    let http = client::fake().with(
        "sabiah.example/*",
        client::response()
            .status(202)
            .json(json!({ "delivery_id": "del-9", "status": "queued" })),
    );
    let event = event("redoaali.reservation.created", json!({ "reservation_id": id }));
    assert!(handle_event(&event, &settings(), None).await?);
    assert!(!handle_event(&event, &settings(), None).await?);

    let receipt = db::query!(
        "SELECT status, error, delivery_id FROM job_receipts
         WHERE event_id = CAST({event.event_id} AS uuid)"
    )
    .select_one_as::<Receipt>()
    .await?
    .or_abort(500)?;
    assert_eq!(receipt.status, "sent");
    assert_eq!(receipt.delivery_id.as_deref(), Some("del-9"));
    assert!(receipt.error.is_none());
    http.assert_sent_count(2);
    Ok(())
}

#[laravel::test]
async fn permanent_failure_is_recorded_without_retry(_app: Application) -> laravel::Result<()> {
    let (id, _, _) = reservation().await?;
    let _http = client::fake().with(
        "sabiah.example/*",
        client::response()
            .status(404)
            .json(json!({ "error_code": "TEMPLATE_NOT_FOUND" })),
    );
    let event = event("redoaali.reservation.created", json!({ "reservation_id": id }));
    assert!(handle_event(&event, &settings(), None).await?);

    let receipt = db::query!(
        "SELECT status, error, delivery_id FROM job_receipts
         WHERE event_id = CAST({event.event_id} AS uuid)"
    )
    .select_one_as::<Receipt>()
    .await?
    .or_abort(500)?;
    assert_eq!(receipt.status, "failed");
    assert!(receipt.error.unwrap_or_default().contains("404"));
    assert!(receipt.delivery_id.is_none());
    Ok(())
}

#[laravel::test]
async fn admin_digest_uses_the_configured_recipient(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "sabiah.example/*",
        client::response()
            .status(202)
            .json(json!({ "delivery_id": "digest-1", "status": "queued" })),
    );
    let event = event(
        "redoaali.jobs.admin-digest",
        json!({ "week_start": "2026-12-07", "reservations": 4 }),
    );
    assert!(handle_event(&event, &settings(), Some("admin@example.test")).await?);
    http.assert_sent(|request| {
        request.data()["to"].as_str() == Some("admin@example.test")
            && request.data()["template"] == notifications::DIGEST_TEMPLATE
            && request.data()["data"]["reservations"].as_i64() == Some(4)
    });
    Ok(())
}
