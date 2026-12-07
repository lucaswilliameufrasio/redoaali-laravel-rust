use laravel::db;
use laravel::prelude::*;
use serde::Serialize;

#[derive(db::FromRow, Serialize)]
pub struct Overview {
    pub donors: i64,
    pub beneficiaries: i64,
    pub near_expiry: i64,
    pub reservations: i64,
}

pub async fn load() -> laravel::Result<Overview> {
    db::query!(
        "SELECT
            (SELECT count(*) FROM users WHERE status AND permission_access = 2) AS donors,
            (SELECT count(*) FROM users WHERE status AND permission_access = 3) AS beneficiaries,
            (SELECT count(*) FROM produtos p JOIN users u ON u.id = p.userowner_id
             WHERE p.amount > 0 AND u.status AND p.available_until > statement_timestamp()
               AND p.available_until <= statement_timestamp() + interval '48 hours') AS near_expiry,
            (SELECT count(*) FROM reservas
             WHERE created_at >= statement_timestamp() - interval '7 days') AS reservations"
    )
    .select_one_as::<Overview>()
    .await?
    .or_abort(500)
}
