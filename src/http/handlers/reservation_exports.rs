use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;

use crate::models::{
    User,
    user::{ADMIN, DONOR},
};

#[derive(db::FromRow)]
struct Row {
    reserva_id: i64,
    created_at: String,
    name_product: String,
    amount: i32,
    business_name: String,
    representative_name: String,
    email: String,
    telefone: Option<String>,
    celular: Option<String>,
    name_place: String,
    address: String,
    pickup_from: String,
    pickup_until: String,
    pickup_instructions: String,
}

const COLUMNS: [&str; 14] = [
    "reserva",
    "criada_em",
    "produto",
    "quantidade",
    "instituicao",
    "representante",
    "email",
    "telefone",
    "celular",
    "local",
    "endereco",
    "retirada_de",
    "retirada_ate",
    "instrucoes",
];

pub async fn donor(user: Authenticated<User>) -> laravel::Result<Response> {
    user.allow(DONOR)?;
    export(Some(user.id), "redoaali-reservas.csv").await
}

pub async fn admin(user: Authenticated<User>) -> laravel::Result<Response> {
    user.allow(ADMIN)?;
    export(None, "redoaali-reservas-todas.csv").await
}

async fn export(scope: Option<i64>, filename: &str) -> laravel::Result<Response> {
    let rows = db::query!(
        "SELECT i.reserva_id,
                to_char(r.created_at AT TIME ZONE 'America/Santarem', 'YYYY-MM-DD HH24:MI') AS created_at,
                i.name_product, i.amount,
                u.business_name, u.representative_name, u.email,
                tel.numero AS telefone, cel.numero AS celular,
                i.name_place, i.address,
                to_char(i.pickup_from AT TIME ZONE 'America/Santarem', 'YYYY-MM-DD HH24:MI') AS pickup_from,
                to_char(i.pickup_until AT TIME ZONE 'America/Santarem', 'YYYY-MM-DD HH24:MI') AS pickup_until,
                i.pickup_instructions
         FROM produtos_reserva i
         JOIN reservas r ON r.id = i.reserva_id
         JOIN users u ON u.id = r.user_id
         LEFT JOIN telefones tel ON tel.userowner_id = u.id AND tel.tipo = 'telefone'
         LEFT JOIN telefones cel ON cel.userowner_id = u.id AND cel.tipo = 'celular'
         WHERE i.donor_id = COALESCE(CAST({scope} AS bigint), i.donor_id)
         ORDER BY i.reserva_id DESC, i.id"
    )
    .select_as::<Row>()
    .await?;

    let mut csv = String::from("\u{feff}");
    csv.push_str(&line(
        &COLUMNS.iter().map(|column| (*column).to_owned()).collect::<Vec<_>>(),
    ));
    for row in rows {
        csv.push_str(&line(&[
            row.reserva_id.to_string(),
            row.created_at,
            row.name_product,
            row.amount.to_string(),
            row.business_name,
            row.representative_name,
            row.email,
            row.telefone.unwrap_or_default(),
            row.celular.unwrap_or_default(),
            row.name_place,
            row.address,
            row.pickup_from,
            row.pickup_until,
            row.pickup_instructions,
        ]));
    }

    Ok(csv
        .with_header("content-type", "text/csv; charset=utf-8")
        .with_header("content-disposition", format!("attachment; filename=\"{filename}\"")))
}

fn line(values: &[String]) -> String {
    let mut line = values.iter().map(|value| field(value)).collect::<Vec<_>>().join(",");
    line.push_str("\r\n");
    line
}

fn field(value: &str) -> String {
    let guarded = if matches!(value.chars().next(), Some('=' | '+' | '-' | '@' | '\t' | '\r')) {
        format!("'{value}")
    } else {
        value.to_owned()
    };
    format!("\"{}\"", guarded.replace('"', "\"\""))
}
