#![allow(dead_code)]

use app::models::User;
use laravel::db;
use laravel::prelude::*;
use serde_json::{Value, json};

pub const PASSWORD: &str = "A synthetic test password!";

pub async fn account(role: i16, label: &str, active: bool) -> laravel::Result<User> {
    let password = laravel::hash::make(PASSWORD).await?.into_string();
    let email = format!("{label}@redoaali.test");
    let id = db::query!(
        "INSERT INTO users (business_name, representative_name, email, password, permission_access,
                            status, cnpj, created_at, updated_at)
         VALUES ({label}, 'Test representative', {email}, {password}, {role}, {active},
            CASE WHEN {role} = 1 THEN NULL
                ELSE lpad(nextval(pg_get_serial_sequence('users', 'id'))::text, 14, '1')
            END, now(), now()) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .or_abort(500)?;
    User::find_or_fail(id).await
}

pub async fn address(user: &User) -> laravel::Result<i64> {
    db::query!(
        "INSERT INTO enderecos (userowner_id, name_place, address, type)
         VALUES ({user.id}, 'Test shop', 'Test street', 'market') RETURNING id"
    )
    .insert_returning_id()
    .await?
    .or_abort(500)
}

pub async fn offer(user: &User, place: i64, name: &str, amount: i32, day_offset: i32) -> laravel::Result<i64> {
    db::query!(
        "INSERT INTO produtos (userowner_id, id_local, name_product, amount,
                               datadisponivel, horarioinicial, horariofinal, pickup_instructions)
         VALUES ({user.id}, {place}, {name}, {amount},
            (statement_timestamp() AT TIME ZONE 'America/Santarem')::date + {day_offset},
            time '00:00:00', time '23:59:59.999999', 'Show reservation number') RETURNING id"
    )
    .insert_returning_id()
    .await?
    .or_abort(500)
}

pub async fn product_input(place: i64) -> laravel::Result<Value> {
    let date = db::query!("SELECT (now() AT TIME ZONE 'America/Santarem')::date::text")
        .scalar::<String>()
        .await?
        .or_abort(500)?;
    Ok(json!({
        "name_product": "Abóboras",
        "amount": 4,
        "id_local": place,
        "datadisponivel": date,
        "horarioinicial": "00:00",
        "horariofinal": "23:59:59",
        "pickup_instructions": "Entrada pela lateral",
    }))
}

pub fn address_input() -> Value {
    json!({
        "name_place": "Galpão",
        "address": "Rua de teste, 18",
        "type": "feira",
        "lat": "-2.438",
        "lng": "-54.699",
    })
}
