use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{User, user::DONOR};

use super::pagination::{Filters, Listing};

#[derive(db::FromRow, Serialize)]
pub struct Place {
    pub id: i64,
    pub name_place: String,
    pub address: String,
}

#[derive(db::FromRow, Serialize)]
struct Address {
    id: i64,
    name_place: String,
    address: String,
    lat: Option<f64>,
    lng: Option<f64>,
    #[serde(rename = "type")]
    place_type: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddressInput {
    #[validate(required, max_length(60))]
    name_place: String,
    #[validate(required, max_length(240))]
    address: String,
    #[validate(required, max_length(30))]
    #[serde(rename = "type")]
    place_type: String,
    #[serde(default)]
    lat: Option<String>,
    #[serde(default)]
    lng: Option<String>,
}

impl AddressInput {
    fn coordinates(&self) -> laravel::Result<(Option<f64>, Option<f64>)> {
        let latitude = self.lat.as_deref().unwrap_or_default().trim();
        let longitude = self.lng.as_deref().unwrap_or_default().trim();
        if latitude.is_empty() && longitude.is_empty() {
            return Ok((None, None));
        }
        if let (Ok(lat), Ok(lng)) = (latitude.parse::<f64>(), longitude.parse::<f64>())
            && (-90.0..=90.0).contains(&lat)
            && (-180.0..=180.0).contains(&lng)
        {
            return Ok((Some(lat), Some(lng)));
        }
        invalid!(lat => "Informe latitude e longitude válidas ou deixe ambos os campos vazios.");
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    user.allow(DONOR)?;
    let before = filters.cursor();
    let q = filters.search();
    let rows = db::query!(
        "SELECT id, name_place, address, lat, lng, type AS place_type FROM enderecos
         WHERE userowner_id = {user.id} AND id < {before}
           AND strpos(lower(name_place || ' ' || address), lower({q})) > 0
         ORDER BY id DESC LIMIT 21"
    )
    .select_as::<Address>()
    .await?;
    Ok(inertia::render(
        "Addresses",
        props! { listing => Listing::new(rows, |row| row.id), q },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<AddressInput>) -> laravel::Result<Redirect> {
    user.allow(DONOR)?;
    let (lat, lng) = input.coordinates()?;
    let place_type = input.place_type.trim();
    let name = input.name_place.trim();
    let address = input.address.trim();
    db::query!(
        "INSERT INTO enderecos (userowner_id, name_place, address, type, lat, lng)
         VALUES ({user.id}, {name}, {address}, {place_type}, {lat}, {lng})"
    )
    .insert()
    .await?;
    inertia::flash("notice", "Endereço cadastrado.")?;
    Ok(Redirect::to("/enderecos"))
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    user.allow(DONOR)?;
    let address = db::query!(
        "SELECT id, name_place, address, lat, lng, type AS place_type FROM enderecos
         WHERE id = {id} AND userowner_id = {user.id}"
    )
    .select_one_as::<Address>()
    .await?
    .or_abort(404)?;
    Ok(inertia::render("AddressEdit", props! { address }))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<AddressInput>,
) -> laravel::Result<Redirect> {
    user.allow(DONOR)?;
    let (lat, lng) = input.coordinates()?;
    let place_type = input.place_type.trim();
    let name = input.name_place.trim();
    let address = input.address.trim();
    let updated = db::query!(
        "UPDATE enderecos SET name_place = {name}, address = {address},
            type = {place_type}, lat = {lat}, lng = {lng}
         WHERE id = {id} AND userowner_id = {user.id}"
    )
    .update()
    .await?;
    if updated == 0 {
        return Err(laravel::abort(404));
    }
    inertia::flash("notice", "Endereço atualizado.")?;
    Ok(Redirect::to("/enderecos"))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    user.allow(DONOR)?;
    let result = db::query!("DELETE FROM enderecos WHERE id = {id} AND userowner_id = {user.id}")
        .delete()
        .await;
    match result {
        Ok(0) => return Err(laravel::abort(404)),
        Err(error) if db::is_foreign_key_violation(&error) => {
            invalid!(address => "Mova ou remova os produtos deste local antes de excluir o endereço.");
        }
        result => {
            result?;
        }
    }
    inertia::flash("notice", "Endereço removido.")?;
    Ok(Redirect::to("/enderecos"))
}

pub async fn places(owner: i64) -> laravel::Result<Vec<Place>> {
    db::query!(
        "SELECT id, name_place, address FROM enderecos
                WHERE userowner_id = {owner} ORDER BY name_place, id"
    )
    .select_as::<Place>()
    .await
}

pub async fn require_place(id: i64, owner: i64) -> laravel::Result<()> {
    db::query!("SELECT id FROM enderecos WHERE id = {id} AND userowner_id = {owner} FOR KEY SHARE")
        .scalar::<i64>()
        .await?
        .or_abort(404)?;
    Ok(())
}
