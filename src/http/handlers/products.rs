use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::audit;
use crate::models::{
    User,
    user::{ADMIN, DONOR},
};

use super::{
    addresses,
    pagination::{Filters, Listing},
};

#[derive(db::FromRow, Serialize)]
pub struct Product {
    pub id: i64,
    pub userowner_id: i64,
    pub id_local: i64,
    pub name_product: String,
    pub amount: i32,
    pub datadisponivel: Date,
    pub horarioinicial: Time,
    pub horariofinal: Time,
    pub pickup_instructions: String,
    pub name_place: String,
    pub address: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductInput {
    #[validate(required, max_length(160))]
    name_product: String,
    amount: i32,
    id_local: i64,
    datadisponivel: String,
    horarioinicial: String,
    horariofinal: String,
    #[validate(max_length(500))]
    pickup_instructions: Option<String>,
}

impl ProductInput {
    fn window(&self) -> laravel::Result<(Date, Time, Time)> {
        if self.amount < 0 {
            invalid!(amount => "A quantidade deve ser um inteiro maior ou igual a zero.");
        }
        let Ok(date) = self.datadisponivel.parse::<Date>() else {
            invalid!(datadisponivel => "Informe uma data válida.");
        };
        let (Ok(start), Ok(end)) = (self.horarioinicial.parse::<Time>(), self.horariofinal.parse::<Time>()) else {
            invalid!(horarioinicial => "Informe os horários da retirada.");
        };
        if start >= end {
            invalid!(horariofinal => "O horário final deve ser posterior ao inicial.");
        }
        Ok((date, start, end))
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    user.allow(DONOR)?;
    listing(Some(user.id), filters).await
}

pub async fn listing(owner: Option<i64>, filters: Filters) -> laravel::Result<Page> {
    let before = filters.cursor();
    let q = filters.search();
    let rows = db::query!(
        "SELECT p.id, p.userowner_id, p.id_local, p.name_product, p.amount,
            p.datadisponivel, p.horarioinicial, p.horariofinal, p.pickup_instructions,
            a.name_place, a.address
         FROM produtos p JOIN enderecos a ON a.id = p.id_local
         WHERE p.id < {before} AND p.userowner_id = COALESCE(CAST({owner} AS bigint), p.userowner_id)
           AND strpos(lower(p.name_product), lower({q})) > 0
         ORDER BY p.id DESC LIMIT 21"
    )
    .select_as::<Product>()
    .await?;
    Ok(inertia::render(
        "Products",
        props! {
            listing => Listing::new(rows, |row| row.id), q, admin => owner.is_none()
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.allow(DONOR)?;
    Ok(inertia::render(
        "ProductEdit",
        props! { places => addresses::places(user.id).await? },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<ProductInput>) -> laravel::Result<Redirect> {
    user.allow(DONOR)?;
    let (date, start, end) = input.window()?;
    let name = input.name_product.trim();
    let instructions = input.pickup_instructions.as_deref().unwrap_or_default().trim();
    db::transaction(async |_| {
        addresses::require_place(input.id_local, user.id).await?;
        let id = db::query!(
            "INSERT INTO produtos (userowner_id, id_local, name_product, amount,
                datadisponivel, horarioinicial, horariofinal, pickup_instructions)
             VALUES ({user.id}, {input.id_local}, {name}, {input.amount},
                {date}, {start}, {end}, {instructions}) RETURNING id"
        )
        .insert_returning_id()
        .await?
        .or_abort(500)?;
        record_change(user.id, id, "created").await
    })
    .await?;
    finish(false, "Produto cadastrado.")
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    user.allow(DONOR)?;
    edit_page(id, Some(user.id)).await
}

pub async fn edit_page(id: i64, owner: Option<i64>) -> laravel::Result<Page> {
    let product = db::query!(
        "SELECT p.id, p.userowner_id, p.id_local, p.name_product, p.amount,
            p.datadisponivel, p.horarioinicial, p.horariofinal, p.pickup_instructions,
            a.name_place, a.address
         FROM produtos p JOIN enderecos a ON a.id = p.id_local
         WHERE p.id = {id} AND p.userowner_id = COALESCE(CAST({owner} AS bigint), p.userowner_id)"
    )
    .select_one_as::<Product>()
    .await?
    .or_abort(404)?;
    let places = addresses::places(product.userowner_id).await?;
    Ok(inertia::render(
        "ProductEdit",
        props! { product, places, admin => owner.is_none() },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<ProductInput>,
) -> laravel::Result<Redirect> {
    user.allow(DONOR)?;
    update_product(&user, id, input).await
}

pub async fn update_product(user: &User, id: i64, input: ProductInput) -> laravel::Result<Redirect> {
    let admin = user.permission_access == ADMIN;
    let (date, start, end) = input.window()?;
    let name = input.name_product.trim();
    let instructions = input.pickup_instructions.as_deref().unwrap_or_default().trim();
    db::transaction(async |_| {
        let current = lock_product(user, id).await?;
        addresses::require_place(input.id_local, current.userowner_id).await?;
        let after = db::query!(
            "UPDATE produtos p SET id_local = {input.id_local}, name_product = {name},
                amount = {input.amount}, datadisponivel = {date}, horarioinicial = {start},
                horariofinal = {end}, pickup_instructions = {instructions},
                updated_at = now()
             WHERE p.id = {id} RETURNING to_jsonb(p)::text AS snapshot"
        )
        .update_returning()
        .await?
        .or_abort(404)?;
        if admin {
            let after: String = after.try_get("snapshot")?;
            audit::append(
                user.id,
                "product.updated",
                "product",
                id,
                Some(&current.snapshot),
                Some(&after),
            )
            .await?;
        }
        record_change(user.id, id, "updated").await
    })
    .await?;
    finish(admin, "Produto atualizado.")
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    user.allow(DONOR)?;
    delete_product(&user, id).await
}

pub async fn delete_product(user: &User, id: i64) -> laravel::Result<Redirect> {
    let admin = user.permission_access == ADMIN;
    db::transaction(async |_| {
        let current = lock_product(user, id).await?;
        db::query!("DELETE FROM produtos WHERE id = {id}").delete().await?;
        if admin {
            audit::append(user.id, "product.deleted", "product", id, Some(&current.snapshot), None).await?;
        }
        record_change(user.id, id, "deleted").await
    })
    .await?;
    finish(admin, "Produto excluído.")
}

#[derive(db::FromRow)]
struct LockedProduct {
    userowner_id: i64,
    snapshot: String,
}

async fn lock_product(user: &User, id: i64) -> laravel::Result<LockedProduct> {
    let owner = (user.permission_access != ADMIN).then_some(user.id);
    db::query!(
        "SELECT userowner_id, to_jsonb(p)::text AS snapshot FROM produtos p
         WHERE id = {id} AND userowner_id = COALESCE(CAST({owner} AS bigint), userowner_id)
         FOR UPDATE"
    )
    .select_one_as::<LockedProduct>()
    .await?
    .or_abort(404)
}

pub async fn record_change(actor: i64, id: i64, action: &str) -> laravel::Result<()> {
    audit::event(
        "redoaali.product.updated",
        &json!({
            "product_id": id, "actor_id": actor, "action": action
        }),
    )
    .await
}

fn finish(admin: bool, message: &str) -> laravel::Result<Redirect> {
    inertia::flash("notice", message)?;
    Ok(Redirect::to(if admin { "/admin/listaprodutos" } else { "/produtos" }))
}
