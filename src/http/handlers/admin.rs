use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::actions::{audit, operations, overview};
use crate::models::{User, user::ADMIN};

use super::pagination::{Filters, Listing};
use super::products::{self, ProductInput};

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.allow(ADMIN)?;
    Ok(inertia::render(
        "Admin",
        props! { overview => overview::load().await?, health => operations::health().await? },
    ))
}

#[derive(db::FromRow, Serialize)]
struct Account {
    id: i64,
    business_name: String,
    representative_name: String,
    email: String,
    cnpj: String,
    role: String,
    status: bool,
}

pub async fn users(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    user.allow(ADMIN)?;
    let before = filters.cursor();
    let q = filters.search();
    let accounts = db::query!(
        "SELECT u.id, u.business_name, u.representative_name, u.email, u.cnpj, p.name AS role, u.status
         FROM users u JOIN permission_levels p ON p.id = u.permission_access
         WHERE u.permission_access IN (2, 3) AND u.id < {before}
           AND strpos(lower(u.business_name || ' ' || u.email || ' ' || u.cnpj), lower({q})) > 0
         ORDER BY u.id DESC LIMIT 21"
    )
    .select_as::<Account>()
    .await?;
    Ok(inertia::render(
        "AdminUsers",
        props! { listing => Listing::new(accounts, |row| row.id), q },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Status {
    status: bool,
}

pub async fn update_status(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<Status>,
) -> laravel::Result<Redirect> {
    user.allow(ADMIN)?;
    db::transaction(async |_| {
        let old = db::query!("SELECT status FROM users WHERE id = {id} AND permission_access IN (2, 3) FOR UPDATE")
            .scalar::<bool>()
            .await?
            .or_abort(404)?;
        if old == input.status {
            return Ok(());
        }
        db::query!("UPDATE users SET status = {input.status}, updated_at = now() WHERE id = {id}")
            .update()
            .await?;
        audit::append(
            user.id,
            "user.status_changed",
            "user",
            id,
            Some(&json!({ "status": old }).to_string()),
            Some(&json!({ "status": input.status }).to_string()),
        )
        .await
    })
    .await?;
    inertia::flash(
        "notice",
        if input.status {
            "Conta ativada."
        } else {
            "Conta desativada."
        },
    )?;
    Ok(Redirect::to("/admin/listausuarios"))
}

pub async fn product_list(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    user.allow(ADMIN)?;
    products::listing(None, filters).await
}

pub async fn product_edit(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    user.allow(ADMIN)?;
    products::edit_page(id, None).await
}

pub async fn product_update(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<ProductInput>,
) -> laravel::Result<Redirect> {
    user.allow(ADMIN)?;
    products::update_product(&user, id, input).await
}

pub async fn product_delete(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    user.allow(ADMIN)?;
    products::delete_product(&user, id).await
}
