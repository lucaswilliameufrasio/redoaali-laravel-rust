use laravel::db;
use serde_json::json;

use super::audit;

pub async fn enqueue() -> laravel::Result<()> {
    db::transaction(async |_| {
        let week = db::query!(
            "INSERT INTO digest_weeks
             VALUES (date_trunc('week', statement_timestamp() AT TIME ZONE 'America/Santarem')::date)
             ON CONFLICT DO NOTHING RETURNING week_start::text AS week"
        )
        .insert_returning()
        .await?;
        let Some(week) = week else {
            return Ok(());
        };
        let week: String = week.try_get("week")?;
        let count = db::query!(
            "SELECT count(*) FROM reservas
             WHERE created_at >= ((CAST({week} AS date) - 7)::timestamp AT TIME ZONE 'America/Santarem')
               AND created_at < (CAST({week} AS date)::timestamp AT TIME ZONE 'America/Santarem')"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
        audit::event(
            "redoaali.jobs.admin-digest",
            &json!({
                "week_start": week,
                "reservations": count
            }),
        )
        .await
    })
    .await
}
