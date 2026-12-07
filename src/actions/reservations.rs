use laravel::db;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::json;

use super::audit;

pub async fn lock_cart(user_id: i64) -> laravel::Result<()> {
    db::query!("SELECT id FROM users WHERE id = {user_id} AND status AND permission_access = 3 FOR UPDATE")
        .scalar::<i64>()
        .await?
        .or_abort(403)?;
    Ok(())
}

pub async fn reserve(user_id: i64, key: Uuid) -> laravel::Result<i64> {
    let key = key.to_string();
    db::transaction(async |_| {
        lock_cart(user_id).await?;
        let existing =
            db::query!("SELECT id FROM reservas WHERE user_id = {user_id} AND request_key = CAST({key} AS uuid)")
                .scalar::<i64>()
                .await?;
        if let Some(id) = existing {
            return Ok(id);
        }

        let count = db::query!("SELECT count(*) FROM cart_items WHERE user_id = {user_id}")
            .scalar::<i64>()
            .await?
            .unwrap_or_default();
        if count == 0 {
            invalid!(cart => "Adicione um produto antes de reservar.");
        }
        let locked = db::query!(
            "SELECT p.id FROM produtos p JOIN cart_items c ON c.produto_id = p.id
             WHERE c.user_id = {user_id} ORDER BY p.id FOR UPDATE OF p"
        )
        .select()
        .await?;
        if locked.len() as i64 != count {
            invalid!(cart => "Um dos produtos não está mais disponível. Revise o carrinho.");
        }

        let updated = db::query!(
            "UPDATE produtos p SET amount = p.amount - c.amount, updated_at = now()
             FROM cart_items c, users donor
             WHERE c.user_id = {user_id} AND c.produto_id = p.id
               AND donor.id = p.userowner_id AND donor.status AND donor.permission_access = 2
               AND p.amount >= c.amount AND p.available_from <= statement_timestamp()
               AND p.available_until > statement_timestamp()"
        )
        .update()
        .await?;
        if updated != count as u64 {
            invalid!(cart => "Um produto saiu da janela de retirada ou não tem estoque suficiente. Revise o carrinho.");
        }

        let id = db::query!(
            "INSERT INTO reservas (user_id, request_key) VALUES ({user_id}, CAST({key} AS uuid))
             RETURNING id"
        )
        .insert_returning_id()
        .await?
        .or_abort(500)?;
        db::query!(
            "INSERT INTO produtos_reserva (reserva_id, produto_id, donor_id, name_product,
                amount, name_place, address, pickup_from, pickup_until, pickup_instructions)
             SELECT {id}, p.id, p.userowner_id, p.name_product, c.amount, a.name_place, a.address,
                p.available_from, p.available_until, p.pickup_instructions
             FROM cart_items c JOIN produtos p ON p.id = c.produto_id
             JOIN enderecos a ON a.id = p.id_local WHERE c.user_id = {user_id}"
        )
        .insert()
        .await?;
        let snapshot = db::query!(
            "SELECT jsonb_build_object('items', jsonb_agg(
                jsonb_build_object('product_id', produto_id, 'amount', amount) ORDER BY produto_id
             ))::text FROM produtos_reserva WHERE reserva_id = {id}"
        )
        .scalar::<String>()
        .await?
        .or_abort(500)?;
        audit::append(user_id, "reservation.created", "reservation", id, None, Some(&snapshot)).await?;
        audit::event("redoaali.reservation.created", &json!({ "reservation_id": id })).await?;
        db::query!(
            "INSERT INTO outbox (event_type, payload)
             SELECT 'redoaali.product.updated', jsonb_build_object(
                'product_id', produto_id, 'reservation_id', CAST({id} AS bigint),
                'actor_id', CAST({user_id} AS bigint), 'action', 'reserved'
             ) FROM cart_items WHERE user_id = {user_id}"
        )
        .insert()
        .await?;
        db::query!("DELETE FROM cart_items WHERE user_id = {user_id}")
            .delete()
            .await?;
        Ok(id)
    })
    .await
}
