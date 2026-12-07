use laravel::db;
use serde_json::{Value, json};

pub async fn event(subject: &str, payload: &Value) -> laravel::Result<()> {
    let payload = payload.to_string();
    db::query!("INSERT INTO outbox (event_type, payload) VALUES ({subject}, CAST({payload} AS jsonb))")
        .insert()
        .await?;
    Ok(())
}

pub async fn append(
    actor: i64,
    action: &str,
    entity: &str,
    id: i64,
    before: Option<&str>,
    after: Option<&str>,
) -> laravel::Result<()> {
    let audit_id = db::query!(
        "INSERT INTO audit_log (actor_id, action, entity, entity_id, before, after)
         VALUES ({actor}, {action}, {entity}, {id}, CAST({before} AS jsonb), CAST({after} AS jsonb))
         RETURNING id"
    )
    .insert_returning_id()
    .await?
    .ok_or_else(|| laravel::Error::msg("Audit insert did not return an ID."))?;
    event(
        &format!("redoaali.audit.{entity}"),
        &json!({
            "audit_id": audit_id,
            "actor_id": actor,
            "action": action,
            "entity_id": id,
        }),
    )
    .await
}
