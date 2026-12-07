use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::reservations::lock_cart;
use crate::models::{User, user::BENEFICIARY};

#[derive(db::FromRow, Serialize)]
struct CartItem {
    id: i64,
    name_product: String,
    amount: i32,
    stock: i32,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.allow(BENEFICIARY)?;
    let items = db::query!(
        "SELECT c.produto_id AS id, COALESCE(p.name_product, c.name_product) AS name_product,
                c.amount, COALESCE(a.amount, 0) AS stock
         FROM cart_items c LEFT JOIN produtos p ON p.id = c.produto_id
         LEFT JOIN available_products a ON a.id = p.id
         WHERE c.user_id = {user.id} ORDER BY name_product, id"
    )
    .select_as::<CartItem>()
    .await?;
    Ok(inertia::render(
        "Cart",
        props! { items, request_key => laravel::str::uuid().to_string() },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Add {
    id: i64,
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<Add>) -> laravel::Result<Redirect> {
    user.allow(BENEFICIARY)?;
    db::transaction(async |_| {
        lock_cart(user.id).await?;
        require_stock(input.id, 1).await?;
        db::query!(
            "INSERT INTO cart_items (user_id, produto_id, amount, name_product)
             SELECT {user.id}, id, 1, name_product FROM produtos WHERE id = {input.id}
             ON CONFLICT (user_id, produto_id) DO NOTHING"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/carrinho"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Quantity {
    amount: i32,
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<Quantity>,
) -> laravel::Result<Redirect> {
    user.allow(BENEFICIARY)?;
    if input.amount <= 0 {
        invalid!(amount => "A quantidade deve ser um inteiro positivo.");
    }
    db::transaction(async |_| {
        lock_cart(user.id).await?;
        db::query!("SELECT produto_id FROM cart_items WHERE user_id = {user.id} AND produto_id = {id}")
            .scalar::<i64>()
            .await?
            .or_abort(404)?;
        require_stock(id, input.amount).await?;
        let changed =
            db::query!("UPDATE cart_items SET amount = {input.amount} WHERE user_id = {user.id} AND produto_id = {id}")
                .update()
                .await?;
        if changed == 0 {
            return Err(laravel::abort(404));
        }
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/carrinho"))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    user.allow(BENEFICIARY)?;
    db::transaction(async |_| {
        lock_cart(user.id).await?;
        let removed = db::query!("DELETE FROM cart_items WHERE user_id = {user.id} AND produto_id = {id}")
            .delete()
            .await?;
        if removed == 0 {
            return Err(laravel::abort(404));
        }
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/carrinho"))
}

pub async fn clear(user: Authenticated<User>) -> laravel::Result<Redirect> {
    user.allow(BENEFICIARY)?;
    db::transaction(async |_| {
        lock_cart(user.id).await?;
        db::query!("DELETE FROM cart_items WHERE user_id = {user.id}")
            .delete()
            .await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/carrinho"))
}

async fn require_stock(id: i64, amount: i32) -> laravel::Result<()> {
    db::query!("SELECT id FROM produtos WHERE id = {id} FOR SHARE")
        .scalar::<i64>()
        .await?
        .or_abort(404)?;
    let stock = db::query!("SELECT amount FROM available_products WHERE id = {id}")
        .scalar::<i32>()
        .await?
        .unwrap_or_default();
    if amount > stock {
        invalid!(amount => "A quantidade solicitada não está disponível agora.");
    }
    Ok(())
}
