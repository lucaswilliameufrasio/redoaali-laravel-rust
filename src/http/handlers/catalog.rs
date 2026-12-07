use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{User, user::BENEFICIARY};

use super::pagination::{Filters, Listing};

#[derive(db::FromRow, Serialize)]
struct Offer {
    id: i64,
    name_product: String,
    amount: i32,
    available_from: Timestamp,
    available_until: Timestamp,
    name_place: String,
    address: String,
    business_name: String,
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    user.allow(BENEFICIARY)?;
    let q = filters.search();
    let before = filters.cursor();
    let rows = db::query!(
        "SELECT * FROM available_products WHERE id < {before}
         AND strpos(lower(name_product || ' ' || business_name), lower({q})) > 0
         ORDER BY id DESC LIMIT 21"
    )
    .select_as::<Offer>()
    .await?;
    Ok(inertia::render(
        "Catalog",
        props! { listing => Listing::new(rows, |row| row.id), q },
    ))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    user.allow(BENEFICIARY)?;
    let product = db::query!("SELECT * FROM available_products WHERE id = {id}")
        .select_one_as::<Offer>()
        .await?
        .or_abort(404)?;
    Ok(inertia::render("Offer", props! { product }))
}
