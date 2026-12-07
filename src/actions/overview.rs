use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

#[derive(db::FromRow)]
struct Totals {
    donors: i64,
    beneficiaries: i64,
    near_expiry: i64,
    reservations: i64,
}

#[derive(db::FromRow, Serialize)]
pub struct Expiring {
    pub id: i64,
    pub name_product: String,
    pub amount: i32,
    pub available_until: Timestamp,
    pub business_name: String,
}

#[derive(Serialize)]
pub struct Overview {
    pub donors: i64,
    pub beneficiaries: i64,
    pub near_expiry: i64,
    pub reservations: i64,
    pub expiring: Vec<Expiring>,
}

pub async fn load() -> laravel::Result<Overview> {
    let totals = db::query!(
        "SELECT
            (SELECT count(*) FROM users WHERE status AND permission_access = 2) AS donors,
            (SELECT count(*) FROM users WHERE status AND permission_access = 3) AS beneficiaries,
            (SELECT count(*) FROM produtos p JOIN users u ON u.id = p.userowner_id
             WHERE p.amount > 0 AND u.status AND p.available_until > statement_timestamp()
               AND p.available_until <= statement_timestamp() + interval '48 hours') AS near_expiry,
            (SELECT count(*) FROM reservas
             WHERE created_at >= statement_timestamp() - interval '7 days') AS reservations"
    )
    .select_one_as::<Totals>()
    .await?
    .or_abort(500)?;
    let expiring = db::query!(
        "SELECT p.id, p.name_product, p.amount, p.available_until, u.business_name
         FROM produtos p JOIN users u ON u.id = p.userowner_id
         WHERE p.amount > 0 AND u.status AND p.available_until > statement_timestamp()
           AND p.available_until <= statement_timestamp() + interval '48 hours'
         ORDER BY p.available_until, p.id LIMIT 5"
    )
    .select_as::<Expiring>()
    .await?;
    Ok(Overview {
        donors: totals.donors,
        beneficiaries: totals.beneficiaries,
        near_expiry: totals.near_expiry,
        reservations: totals.reservations,
        expiring,
    })
}
