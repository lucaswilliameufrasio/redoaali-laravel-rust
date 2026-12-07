use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{User, user::DONOR};

use super::pagination::{Filters, Listing};

#[derive(db::FromRow, Serialize)]
struct ReservedItem {
    id: i64,
    reserva_id: i64,
    name_product: String,
    amount: i32,
    name_place: String,
    address: String,
    pickup_from: Timestamp,
    pickup_until: Timestamp,
    pickup_instructions: String,
    business_name: String,
    representative_name: String,
    email: String,
    telefone: Option<String>,
    celular: Option<String>,
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    user.allow(DONOR)?;
    let rows = items(user.id, None, filters.cursor()).await?;
    Ok(inertia::render(
        "DonorReservations",
        props! {
            listing => Listing::new(rows, |row| row.id)
        },
    ))
}

pub async fn show(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Query(filters): Query<Filters>,
) -> laravel::Result<Page> {
    user.allow(DONOR)?;
    let rows = items(user.id, Some(id), filters.cursor()).await?;
    if rows.is_empty() {
        return Err(laravel::abort(404));
    }
    Ok(inertia::render(
        "DonorReservations",
        props! {
            listing => Listing::new(rows, |row| row.id), reservation => id
        },
    ))
}

async fn items(donor: i64, reservation: Option<i64>, before: i64) -> laravel::Result<Vec<ReservedItem>> {
    db::query!(
        "SELECT i.id, i.reserva_id, i.name_product, i.amount, i.name_place, i.address,
            i.pickup_from, i.pickup_until, i.pickup_instructions,
            u.business_name, u.representative_name, u.email, tel.numero AS telefone, cel.numero AS celular
         FROM produtos_reserva i JOIN reservas r ON r.id = i.reserva_id
         JOIN users u ON u.id = r.user_id
         LEFT JOIN telefones tel ON tel.userowner_id = u.id AND tel.tipo = 'telefone'
         LEFT JOIN telefones cel ON cel.userowner_id = u.id AND cel.tipo = 'celular'
         WHERE i.donor_id = {donor} AND i.id < {before}
           AND i.reserva_id = COALESCE(CAST({reservation} AS bigint), i.reserva_id)
         ORDER BY i.id DESC LIMIT 21"
    )
    .select_as::<ReservedItem>()
    .await
}
