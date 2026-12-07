use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::reservations::reserve;
use crate::models::{User, user::BENEFICIARY};

use super::pagination::{Filters, Listing};

#[laravel::input]
#[validate(authenticated)]
pub struct Checkout {
    #[validate(required, max_length(36))]
    request_key: String,
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<Checkout>) -> laravel::Result<Redirect> {
    user.allow(BENEFICIARY)?;
    let Ok(key) = Uuid::parse_str(&input.request_key) else {
        invalid!(request_key => "Atualize a página do carrinho antes de reservar.");
    };
    let id = reserve(user.id, key).await?;
    inertia::flash("notice", "Reserva confirmada.")?;
    Ok(Redirect::to(format!("/minhasreservas/{id}")))
}

#[derive(db::FromRow, Serialize)]
struct Summary {
    id: i64,
    created_at: Timestamp,
    total_items: i64,
    pickup_from: Timestamp,
    pickup_until: Timestamp,
    expired: bool,
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    user.allow(BENEFICIARY)?;
    let before = filters.cursor();
    let rows = db::query!(
        "WITH page AS (
            SELECT id, created_at FROM reservas
            WHERE user_id = {user.id} AND id < {before} ORDER BY id DESC LIMIT 21
         )
         SELECT r.id, r.created_at, sum(i.amount) AS total_items,
            min(i.pickup_from) AS pickup_from, max(i.pickup_until) AS pickup_until,
            max(i.pickup_until) <= statement_timestamp() AS expired
         FROM page r JOIN produtos_reserva i ON i.reserva_id = r.id
         GROUP BY r.id, r.created_at ORDER BY r.id DESC"
    )
    .select_as::<Summary>()
    .await?;
    Ok(inertia::render(
        "Reservations",
        props! { listing => Listing::new(rows, |row| row.id) },
    ))
}

#[derive(db::FromRow, Serialize)]
struct Item {
    id: i64,
    name_product: String,
    amount: i32,
    name_place: String,
    address: String,
    pickup_from: Timestamp,
    pickup_until: Timestamp,
    pickup_instructions: String,
    expired: bool,
}

pub async fn show(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    user.allow(BENEFICIARY)?;
    let items = db::query!(
        "SELECT i.id, i.name_product, i.amount, i.name_place, i.address, i.pickup_from,
                i.pickup_until, i.pickup_instructions, i.pickup_until <= statement_timestamp() AS expired
         FROM produtos_reserva i JOIN reservas r ON r.id = i.reserva_id
         WHERE r.id = {id} AND r.user_id = {user.id} ORDER BY i.id"
    )
    .select_as::<Item>()
    .await?;
    if items.is_empty() {
        return Err(laravel::abort(404));
    }
    let expired = items.iter().all(|item| item.expired);
    Ok(inertia::render("Reservation", props! { id, items, expired }))
}
