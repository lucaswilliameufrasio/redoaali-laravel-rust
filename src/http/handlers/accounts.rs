use laravel::auth::{Auth, Authenticated};
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;
use crate::models::user::{BENEFICIARY, DONOR};

#[laravel::auth::page(login)]
pub async fn login() -> Page {
    inertia::render("Login", props! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required)]
    password: Password,
}

pub async fn sign_in(auth: Auth<User>, Valid(input): Valid<Login>) -> laravel::Result<Redirect> {
    let Some(user) = auth.validate(&input.email, &input.password).await? else {
        invalid!(email => "E-mail ou senha inválidos.");
    };
    if !user.status {
        invalid!(email => "Conta inativa. Aguarde a aprovação da administração.");
    }
    auth.login(&user).await?;
    Ok(Redirect::to(user.landing()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/"))
}

pub async fn register() -> Page {
    inertia::render("Register", props! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(160))]
    business_name: String,
    #[validate(required, max_length(160))]
    representative_name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required, confirmed, min_length(8))]
    password: Password,
    #[validate(required, max_length(18))]
    cnpj: String,
    #[validate(required)]
    role: String,
    telefone: Option<String>,
    celular: Option<String>,
    address: Option<String>,
    place_type: Option<String>,
}

pub async fn store(Valid(input): Valid<Registration>) -> laravel::Result<Redirect> {
    let role = match input.role.as_str() {
        "doador" => DONOR,
        "beneficiario" => BENEFICIARY,
        _ => invalid!(role => "Selecione doador ou beneficiário."),
    };
    let cnpj = digits(&input.cnpj, "./- ").unwrap_or_default();
    if cnpj.len() != 14 || cnpj.bytes().all(|digit| digit == cnpj.as_bytes()[0]) {
        invalid!(cnpj => "Informe um CNPJ com 14 dígitos válidos.");
    }
    let contacts = contacts(input.telefone.as_deref(), input.celular.as_deref())?;
    let address = input.address.as_deref().unwrap_or_default().trim();
    let place_type = input.place_type.as_deref().unwrap_or_default().trim();
    if role == DONOR
        && (address.is_empty()
            || address.chars().count() > 240
            || place_type.is_empty()
            || place_type.chars().count() > 30)
    {
        invalid!(address => "Informe o endereço e o tipo do local de retirada.");
    }

    let password = laravel::hash::make(&input.password).await?.into_string();
    let result = db::transaction(async |_| {
        let id = db::query!(
            "INSERT INTO users (business_name, representative_name, email, password, cnpj,
                                permission_access, created_at, updated_at)
             VALUES ({input.business_name}, {input.representative_name}, {input.email},
                     {password}, {cnpj}, {role}, now(), now()) RETURNING id"
        )
        .insert_returning_id()
        .await?
        .ok_or_else(|| laravel::Error::msg("Cadastro não retornou um identificador."))?;
        save_contacts(id, &contacts).await?;

        if role == DONOR {
            let name_place: String = input.business_name.chars().take(60).collect();
            db::query!(
                "INSERT INTO enderecos (userowner_id, name_place, address, type)
                  VALUES ({id}, {name_place}, {address}, {place_type})"
            )
            .insert()
            .await?;
        }
        Ok(())
    })
    .await;
    match result {
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(cnpj => "O e-mail ou CNPJ já está cadastrado.");
        }
        result => result?,
    }
    inertia::flash("notice", "Cadastro criado. Aguarde a aprovação da administração.")?;
    Ok(Redirect::to("/login"))
}

#[derive(db::FromRow, serde::Serialize)]
struct Contact {
    tipo: String,
    numero: String,
}

pub async fn profile(user: Authenticated<User>) -> laravel::Result<Page> {
    user.allow(user.permission_access)?;
    let contacts = db::query!("SELECT tipo, numero FROM telefones WHERE userowner_id = {user.id} ORDER BY tipo")
        .select_as::<Contact>()
        .await?;
    Ok(inertia::render(
        "Profile",
        props! {
            business_name => &user.business_name,
            representative_name => &user.representative_name,
            cnpj => &user.cnpj,
            email => &user.email,
            contacts
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Profile {
    #[validate(required, max_length(160))]
    business_name: String,
    #[validate(required, max_length(160))]
    representative_name: String,
    telefone: Option<String>,
    celular: Option<String>,
}

pub async fn update(user: Authenticated<User>, Valid(input): Valid<Profile>) -> laravel::Result<Redirect> {
    user.allow(user.permission_access)?;
    let contacts = if user.permission_access == DONOR || user.permission_access == BENEFICIARY {
        Some(contacts(input.telefone.as_deref(), input.celular.as_deref())?)
    } else {
        None
    };
    db::transaction(async |_| {
        db::query!(
            "UPDATE users SET business_name = {input.business_name},
                              representative_name = {input.representative_name}, updated_at = now()
             WHERE id = {user.id}"
        )
        .update()
        .await?;
        if let Some(contacts) = &contacts {
            save_contacts(user.id, contacts).await?;
        }
        Ok(())
    })
    .await?;
    inertia::flash("notice", "Perfil atualizado.")?;
    Ok(Redirect::to("/perfil"))
}

fn digits(value: &str, separators: &str) -> Option<String> {
    if !value.chars().all(|c| c.is_ascii_digit() || separators.contains(c)) {
        return None;
    }
    Some(value.chars().filter(char::is_ascii_digit).collect())
}

fn contacts(phone: Option<&str>, mobile: Option<&str>) -> laravel::Result<Vec<Contact>> {
    let mut contacts = Vec::new();
    for (tipo, value, length) in [("telefone", phone, 10), ("celular", mobile, 11)] {
        let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
            continue;
        };
        let number = digits(value, "()- ").unwrap_or_default();
        if number.len() != length {
            invalid!(telefone => "Informe telefones com DDD: 10 dígitos para fixo, 11 para celular.");
        }
        contacts.push(Contact {
            tipo: tipo.into(),
            numero: number,
        });
    }
    if contacts.is_empty() {
        invalid!(telefone => "Informe ao menos um telefone para contato.");
    }
    Ok(contacts)
}

async fn save_contacts(id: i64, contacts: &[Contact]) -> laravel::Result<()> {
    db::query!("DELETE FROM telefones WHERE userowner_id = {id}")
        .delete()
        .await?;
    for contact in contacts {
        db::query!(
            "INSERT INTO telefones (userowner_id, tipo, numero)
             VALUES ({id}, {contact.tipo}, {contact.numero})"
        )
        .insert()
        .await?;
    }
    Ok(())
}
