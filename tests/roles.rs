mod support;

use std::time::Duration;

use app::actions::reservations::reserve;
use app::config::services::Nats;
use app::models::{
    User,
    user::{ADMIN, BENEFICIARY, DONOR},
};
use app::services::jetstream::Broker;
use async_nats::jetstream::consumer::{AckPolicy, pull};
use laravel::config::database::{ConnectionConfig, Source};
use laravel::db;
use laravel::db::sqlx::{
    AssertSqlSafe, Connection as _, Executor as _,
    postgres::{PgConnectOptions, PgConnection},
};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use support::{PASSWORD, account, address, address_input, offer, product_input};

fn registration(role: &str, email: &str, cnpj: &str) -> Value {
    json!({
        "role": role, "email": email, "cnpj": cnpj,
        "business_name": "Organização de teste", "representative_name": "Pessoa de teste",
        "password": PASSWORD, "password_confirmation": PASSWORD,
        "celular": "(93) 91234-5678", "address": "Rua de teste", "place_type": "feira"
    })
}

#[laravel::test]
async fn registration_requires_approval_and_existing_sessions_lose_access(app: Application) -> laravel::Result<()> {
    let admin = account(ADMIN, "admin", true).await?;
    app.get("/produtos").await.assert_redirect_to("/login");
    app.get("/sobre").await.assert_ok().assert_inertia().component("About");
    app.post("/cadastrar")
        .json(registration("admin", "invalid@redoaali.test", "11111111111112"))
        .await
        .assert_unprocessable()
        .assert_invalid(&["role"]);
    let mut invalid = registration("doador", "invalid@redoaali.test", "1");
    invalid["password_confirmation"] = json!("different");
    app.post("/cadastrar")
        .json(invalid)
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    for (role, email, cnpj, permission, landing) in [
        ("doador", "doador@redoaali.test", "12345678000195", DONOR, "/produtos"),
        (
            "beneficiario",
            "beneficiario@redoaali.test",
            "22345678000195",
            BENEFICIARY,
            "/produtosdisponiveis",
        ),
    ] {
        app.post("/cadastrar")
            .json(registration(role, email, cnpj))
            .await
            .assert_redirect_to("/login");
        let id = db::query!("SELECT id FROM users WHERE email = {email}")
            .scalar::<i64>()
            .await?
            .or_abort(500)?;
        let member = User::find_or_fail(id).await?;
        assert_eq!(member.permission_access, permission);
        assert!(!member.status);
        let id = member.id;
        let phone = db::query!("SELECT numero FROM telefones WHERE userowner_id = {id}")
            .scalar::<String>()
            .await?;
        assert_eq!(phone.as_deref(), Some("93912345678"));
        let login = json!({ "email": email, "password": PASSWORD });
        app.post("/login")
            .json(&login)
            .await
            .assert_unprocessable()
            .assert_invalid(&["email"]);
        let status_path = format!("/admin/listausuarios/{id}");
        app.patch(&status_path)
            .acting_as(&admin)
            .json(json!({ "status": true }))
            .await
            .assert_redirect_to("/admin/listausuarios");
        let signed_in = app.post("/login").json(&login).await;
        signed_in.assert_redirect_to(landing);
        app.get(landing).with_cookies_from(&signed_in).await.assert_ok();
        app.patch(&status_path)
            .acting_as(&admin)
            .json(json!({ "status": false }))
            .await
            .assert_redirect_to("/admin/listausuarios");
        app.get(landing).with_cookies_from(&signed_in).await.assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn donor_write_and_read_permissions_are_scoped_to_owned_products_and_addresses(
    app: Application,
) -> laravel::Result<()> {
    let donor = account(DONOR, "donor", true).await?;
    let other = account(DONOR, "other", true).await?;
    let beneficiary = account(BENEFICIARY, "beneficiary", true).await?;
    let other_place = address(&other).await?;
    let other_product = offer(&other, other_place, "Casa do outro doador", 1, 0).await?;
    let owned_place = address(&donor).await?;
    let input = product_input(owned_place).await?;
    for route in ["/enderecos", "/produtos", "/quemreservou", "/cadastrarprodutos"] {
        app.get(route).acting_as(&beneficiary).await.assert_forbidden();
    }
    for route in [
        "/produtosdisponiveis",
        "/carrinho",
        "/minhasreservas",
        "/admin",
        "/admin/listausuarios",
        "/admin/listaprodutos",
    ] {
        app.get(route).acting_as(&donor).await.assert_forbidden();
    }
    app.post("/enderecos")
        .acting_as(&beneficiary)
        .json(address_input())
        .await
        .assert_forbidden();
    app.post("/cadastrarprodutos")
        .acting_as(&beneficiary)
        .json(&input)
        .await
        .assert_forbidden();
    app.post("/concluirreserva")
        .acting_as(&donor)
        .json(json!({ "request_key": laravel::str::uuid().to_string() }))
        .await
        .assert_forbidden();
    let address_path = format!("/enderecos/{other_place}");
    app.get(&address_path).acting_as(&donor).await.assert_not_found();
    app.patch(&address_path)
        .acting_as(&donor)
        .json(address_input())
        .await
        .assert_not_found();
    app.delete(&address_path).acting_as(&donor).await.assert_not_found();
    let product_path = format!("/produtos/{other_product}");
    app.get(&product_path).acting_as(&donor).await.assert_not_found();
    app.patch(&product_path)
        .acting_as(&donor)
        .json(&input)
        .await
        .assert_not_found();
    app.delete(&product_path).acting_as(&donor).await.assert_not_found();
    app.post("/cadastrarprodutos")
        .acting_as(&donor)
        .json(product_input(other_place).await?)
        .await
        .assert_not_found();
    let mut invalid = input.clone();
    invalid["amount"] = json!(-1);
    app.post("/cadastrarprodutos")
        .acting_as(&donor)
        .json(invalid)
        .await
        .assert_unprocessable()
        .assert_invalid(&["amount"]);

    app.post("/enderecos")
        .acting_as(&donor)
        .json(address_input())
        .await
        .assert_redirect_to("/enderecos");
    let new_place = db::query!("SELECT max(id) FROM enderecos WHERE userowner_id = {donor.id}")
        .scalar::<i64>()
        .await?
        .or_abort(500)?;
    assert_ne!(new_place, owned_place);
    app.patch(format!("/enderecos/{new_place}"))
        .acting_as(&donor)
        .json(address_input())
        .await
        .assert_redirect_to("/enderecos");
    app.delete(format!("/enderecos/{new_place}"))
        .acting_as(&donor)
        .await
        .assert_redirect_to("/enderecos");
    app.post("/cadastrarprodutos")
        .acting_as(&donor)
        .json(&input)
        .await
        .assert_redirect_to("/produtos");
    let product = db::query!("SELECT id FROM produtos WHERE userowner_id = {donor.id}")
        .scalar::<i64>()
        .await?
        .or_abort(500)?;
    let path = format!("/produtos/{product}");
    app.get(&path).acting_as(&donor).await.assert_ok();
    app.patch(&path)
        .acting_as(&donor)
        .json(&input)
        .await
        .assert_redirect_to("/produtos");
    app.delete(&path)
        .acting_as(&donor)
        .await
        .assert_redirect_to("/produtos");
    app.get("/produtos")
        .acting_as(&donor)
        .await
        .assert_inertia()
        .has_count("listing.rows", 0);
    app.get(&product_path).acting_as(&other).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn catalog_cart_and_reservation_visibility_enforce_availability_and_ownership(
    app: Application,
) -> laravel::Result<()> {
    let donor = account(DONOR, "donor", true).await?;
    let other_donor = account(DONOR, "other-donor", true).await?;
    let beneficiary = account(BENEFICIARY, "beneficiary", true).await?;
    let other_member = account(BENEFICIARY, "other-member", true).await?;
    let place = address(&donor).await?;
    let current = offer(&donor, place, "Tomate", 3, 0).await?;
    let expired = offer(&donor, place, "Vencido", 9, -1).await?;
    let future = offer(&donor, place, "Futuro", 9, 1).await?;
    offer(&donor, place, "Sem estoque", 0, 0).await?;
    app.get("/produtosdisponiveis")
        .acting_as(&beneficiary)
        .await
        .assert_inertia()
        .component("Catalog")
        .has_count("listing.rows", 1)
        .equals("listing.rows.0.id", current);
    for id in [expired, future] {
        app.get(format!("/produtosdisponiveis/{id}"))
            .acting_as(&beneficiary)
            .await
            .assert_not_found();
        app.post("/carrinho")
            .acting_as(&beneficiary)
            .json(json!({ "id": id }))
            .await
            .assert_unprocessable()
            .assert_invalid(&["amount"]);
    }
    for _ in 0..2 {
        app.post("/carrinho")
            .acting_as(&beneficiary)
            .json(json!({ "id": current }))
            .await
            .assert_redirect_to("/carrinho");
    }
    app.get("/carrinho")
        .acting_as(&beneficiary)
        .await
        .assert_inertia()
        .has_count("items", 1)
        .equals("items.0.amount", 1);
    let path = format!("/carrinho/{current}");
    app.patch(&path)
        .acting_as(&other_member)
        .json(json!({ "amount": 2 }))
        .await
        .assert_not_found();
    for amount in [0, 4] {
        app.patch(&path)
            .acting_as(&beneficiary)
            .json(json!({ "amount": amount }))
            .await
            .assert_unprocessable()
            .assert_invalid(&["amount"]);
    }
    app.delete(&path)
        .acting_as(&beneficiary)
        .await
        .assert_redirect_to("/carrinho");
    app.get("/carrinho")
        .acting_as(&beneficiary)
        .await
        .assert_inertia()
        .has_count("items", 0);
    app.post("/carrinho")
        .acting_as(&beneficiary)
        .json(json!({ "id": current }))
        .await
        .assert_redirect();
    app.delete("/carrinho")
        .acting_as(&beneficiary)
        .await
        .assert_redirect_to("/carrinho");
    app.get("/carrinho")
        .acting_as(&beneficiary)
        .await
        .assert_inertia()
        .has_count("items", 0);

    app.post("/carrinho")
        .acting_as(&beneficiary)
        .json(json!({ "id": current }))
        .await
        .assert_redirect();
    app.patch(&path)
        .acting_as(&beneficiary)
        .json(json!({ "amount": 2 }))
        .await
        .assert_redirect();
    let checkout = json!({ "request_key": laravel::str::uuid().to_string() });
    app.post("/concluirreserva")
        .acting_as(&beneficiary)
        .json(&checkout)
        .await
        .assert_redirect();
    let id = db::query!("SELECT id FROM reservas WHERE user_id = {beneficiary.id}")
        .scalar::<i64>()
        .await?
        .or_abort(500)?;
    let reservation_path = format!("/minhasreservas/{id}");
    app.post("/concluirreserva")
        .acting_as(&beneficiary)
        .json(&checkout)
        .await
        .assert_redirect_to(&reservation_path);
    app.get(&reservation_path)
        .acting_as(&beneficiary)
        .await
        .assert_inertia()
        .component("Reservation")
        .equals("items.0.amount", 2)
        .missing("items.0.email");
    app.get(&reservation_path)
        .acting_as(&other_member)
        .await
        .assert_not_found();
    app.get(&reservation_path).acting_as(&donor).await.assert_forbidden();
    app.get(format!("/quemreservou/{id}"))
        .acting_as(&other_donor)
        .await
        .assert_not_found();
    app.get(format!("/quemreservou/{id}"))
        .acting_as(&donor)
        .await
        .assert_inertia()
        .equals("listing.rows.0.email", &beneficiary.email)
        .equals("listing.rows.0.amount", 2);
    let amount = db::query!("SELECT amount FROM produtos WHERE id = {current}")
        .scalar::<i32>()
        .await?;
    assert_eq!(amount, Some(1));
    Ok(())
}

#[laravel::test]
async fn admin_changes_are_audited_and_other_roles_cannot_make_them(app: Application) -> laravel::Result<()> {
    let donor = account(DONOR, "donor", true).await?;
    let member = account(BENEFICIARY, "beneficiary", true).await?;
    let admin = account(ADMIN, "admin", true).await?;
    let place = address(&donor).await?;
    let id = offer(&donor, place, "Tomate", 2, 0).await?;
    let path = format!("/admin/listaprodutos/{id}");
    let status = format!("/admin/listausuarios/{}", member.id);
    for user in [&donor, &member] {
        app.patch(&status)
            .acting_as(user)
            .json(json!({ "status": false }))
            .await
            .assert_forbidden();
        app.patch(&path)
            .acting_as(user)
            .json(product_input(place).await?)
            .await
            .assert_forbidden();
        app.delete(&path).acting_as(user).await.assert_forbidden();
    }
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin")
        .equals("overview.donors", 1)
        .equals("overview.beneficiaries", 1)
        .equals("overview.near_expiry", 1);
    app.patch(&status)
        .acting_as(&admin)
        .json(json!({ "status": false }))
        .await
        .assert_redirect_to("/admin/listausuarios");
    app.patch(&path)
        .acting_as(&admin)
        .json(product_input(place).await?)
        .await
        .assert_redirect_to("/admin/listaprodutos");
    app.delete(&path)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/listaprodutos");
    app.get(&path).acting_as(&admin).await.assert_not_found();
    let audit = db::query!(
        "SELECT jsonb_agg(jsonb_build_object('action', action, 'before', before, 'after', after)
                          ORDER BY id)::text FROM audit_log WHERE actor_id = {admin.id}"
    )
    .scalar::<String>()
    .await?
    .or_abort(500)?;
    let audit: Value = serde_json::from_str(&audit).map_err(|error| laravel::Error::msg(error.to_string()))?;
    assert_eq!(audit.as_array().map(Vec::len), Some(3));
    assert_eq!(
        audit[0],
        json!({
            "action": "user.status_changed", "before": { "status": true }, "after": { "status": false }
        })
    );
    assert_eq!(audit[1]["before"]["name_product"], "Tomate");
    assert_eq!(audit[1]["after"]["name_product"], "Abóboras");
    assert_eq!(audit[2]["action"], "product.deleted");
    assert!(audit[2]["after"].is_null());
    let append_only = db::transaction(async |_| db::query!("DELETE FROM audit_log").delete().await).await;
    assert!(append_only.is_err());
    Ok(())
}

#[laravel::test]
async fn a_deleted_item_rejects_the_entire_cart_without_charging_stock(app: Application) -> laravel::Result<()> {
    let donor = account(DONOR, "donor", true).await?;
    let member = account(BENEFICIARY, "beneficiary", true).await?;
    let place = address(&donor).await?;
    let kept = offer(&donor, place, "Present item", 6, 0).await?;
    let deleted = offer(&donor, place, "Deleted item", 2, 0).await?;
    for id in [kept, deleted] {
        app.post("/carrinho")
            .acting_as(&member)
            .json(json!({ "id": id }))
            .await
            .assert_redirect_to("/carrinho");
    }
    app.delete(format!("/produtos/{deleted}"))
        .acting_as(&donor)
        .await
        .assert_redirect_to("/produtos");
    app.get("/carrinho")
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("items", 2)
        .equals("items.0.stock", 0);
    app.post("/concluirreserva")
        .acting_as(&member)
        .json(json!({ "request_key": laravel::str::uuid().to_string() }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["cart"]);
    app.assert_database_count("reservas", 0).await;
    app.assert_database_count("cart_items", 2).await;
    let stock = db::query!("SELECT amount FROM produtos WHERE id = {kept}")
        .scalar::<i32>()
        .await?;
    assert_eq!(stock, Some(6));
    app.delete(format!("/carrinho/{deleted}"))
        .acting_as(&member)
        .await
        .assert_redirect();
    db::query!("UPDATE produtos SET datadisponivel = datadisponivel - 1 WHERE id = {kept}")
        .update()
        .await?;
    app.post("/concluirreserva")
        .acting_as(&member)
        .json(json!({ "request_key": laravel::str::uuid().to_string() }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["cart"]);
    app.assert_database_count("reservas", 0).await;
    app.assert_database_count("cart_items", 1).await;
    let stock = db::query!("SELECT amount FROM produtos WHERE id = {kept}")
        .scalar::<i32>()
        .await?;
    assert_eq!(stock, Some(6));
    Ok(())
}

#[laravel::test]
async fn simultaneous_checkout_of_the_last_unit_has_one_winner(_app: Application) -> laravel::Result<()> {
    let control = db::default_connection()?.outside_transaction();
    let name = format!("redoaali_race_{}", laravel::str::uuid().simple());
    let settings = match &control.configuration().source {
        Source::Url(url) => url
            .parse::<PgConnectOptions>()
            .map_err(|error| laravel::Error::msg(error.to_string()))?,
        Source::Postgres(options) => options.clone(),
        _ => return Err(laravel::Error::msg("The checkout race requires PostgreSQL.")),
    };
    // The identifier is generated from a UUID, and this database is owned by this test only.
    let mut connection = PgConnection::connect_with(&settings.clone().database("postgres"))
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    connection
        .execute(AssertSqlSafe(format!("CREATE DATABASE {name}")))
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let scratch = ConnectionConfig::postgres(settings.database(&name));
    let app = app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("SESSION_DRIVER", "memory"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
        ])
        .with_config(move |config, _| {
            config.database.default = "postgres".into();
            config.database.add_connection("postgres", scratch);
        })
        .create();
    let result = run_checkout_race(&app).await;
    drop(app);
    connection
        .execute(AssertSqlSafe(format!("DROP DATABASE {name} WITH (FORCE)")))
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    result
}

async fn run_checkout_race(app: &Application) -> laravel::Result<()> {
    let migration = app.command("migrate --force").await;
    if migration.exit_code() != 0 {
        return Err(laravel::Error::msg("Could not migrate the isolated checkout database."));
    }
    let (first, second, product) = app
        .scope(async || {
            let donor = account(DONOR, "donor", true).await?;
            let first = account(BENEFICIARY, "first", true).await?;
            let second = account(BENEFICIARY, "second", true).await?;
            let product = offer(&donor, address(&donor).await?, "Last unit", 1, 0).await?;
            for member in [&first, &second] {
                db::query!(
                    "INSERT INTO cart_items (user_id, produto_id, amount, name_product)
                 VALUES ({member.id}, {product}, 1, 'Last unit')"
                )
                .insert()
                .await?;
            }
            Ok::<_, laravel::Error>((first, second, product))
        })
        .await?;

    let mut gate = app.scope(async || db::begin().await).await?;
    db::query!(gate, "SELECT id FROM produtos WHERE id = {product} FOR UPDATE")
        .select_one()
        .await?;
    let first_attempt = async {
        app.post("/concluirreserva")
            .acting_as(&first)
            .json(json!({ "request_key": laravel::str::uuid().to_string() }))
            .await
    };
    let second_attempt = async {
        app.post("/concluirreserva")
            .acting_as(&second)
            .json(json!({ "request_key": laravel::str::uuid().to_string() }))
            .await
    };
    let release_gate = async {
        let observed = tokio::time::timeout(
            Duration::from_secs(5),
            app.scope(async || {
                loop {
                    let waiting = db::query!(
                        "SELECT count(*) FROM pg_stat_activity WHERE datname = current_database()
                     AND wait_event_type = 'Lock' AND query LIKE '%FOR UPDATE OF p%'"
                    )
                    .scalar::<i64>()
                    .await?;
                    if waiting == Some(2) {
                        return Ok::<_, laravel::Error>(());
                    }
                    tokio::time::sleep(Duration::from_millis(15)).await;
                }
            }),
        )
        .await;
        gate.rollback().await?;
        observed.map_err(|_| laravel::Error::msg("Did not observe both requests waiting on the product lock."))?
    };
    let (first_response, second_response, gate_result) = tokio::join!(first_attempt, second_attempt, release_gate);
    gate_result?;
    let statuses = [first_response.status().as_u16(), second_response.status().as_u16()];
    if !statuses.contains(&302) || !statuses.contains(&422) {
        return Err(laravel::Error::msg(format!(
            "Unexpected checkout results: {statuses:?}"
        )));
    }
    app.scope(async || {
        let stock = db::query!("SELECT amount FROM produtos WHERE id = {product}")
            .scalar::<i32>()
            .await?;
        let reservations = db::query!("SELECT count(*) FROM reservas").scalar::<i64>().await?;
        let units = db::query!("SELECT sum(amount) FROM produtos_reserva")
            .scalar::<i64>()
            .await?;
        if (stock, reservations, units) != (Some(0), Some(1), Some(1)) {
            return Err(laravel::Error::msg(
                "Both checkouts did not leave exactly one reservation and zero stock.",
            ));
        }
        Ok(())
    })
    .await
}

#[laravel::test]
async fn reservation_csv_exports_are_scoped_and_escape_fields(app: Application) -> laravel::Result<()> {
    let donor_a = account(DONOR, "donor-a", true).await?;
    let donor_b = account(DONOR, "donor-b", true).await?;
    let member = account(BENEFICIARY, "member", true).await?;
    let admin = account(ADMIN, "admin", true).await?;
    let place_a = address(&donor_a).await?;
    let place_b = address(&donor_b).await?;
    let tomato = offer(&donor_a, place_a, "Tomate, \"especial\"", 2, 0).await?;
    let mango = offer(&donor_b, place_b, "Manga", 2, 0).await?;
    for id in [tomato, mango] {
        db::query!(
            "INSERT INTO cart_items (user_id, produto_id, amount, name_product)
             SELECT {member.id}, id, 1, name_product FROM produtos WHERE id = {id}"
        )
        .insert()
        .await?;
    }
    reserve(member.id, laravel::str::uuid()).await?;

    app.get("/quemreservou/exportar")
        .acting_as(&donor_a)
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/csv")
        .assert_header_contains("content-disposition", "attachment")
        .assert_see("\"Tomate, \"\"especial\"\"\"")
        .assert_see(&member.email)
        .assert_dont_see("Manga");
    app.get("/quemreservou/exportar")
        .acting_as(&donor_b)
        .await
        .assert_ok()
        .assert_see("Manga")
        .assert_dont_see("Tomate");
    app.get("/admin/reservas/exportar")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Tomate")
        .assert_see("Manga");
    for user in [&member, &donor_a] {
        app.get("/admin/reservas/exportar")
            .acting_as(user)
            .await
            .assert_forbidden();
    }
    app.get("/quemreservou/exportar")
        .acting_as(&member)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn jetstream_deduplicates_a_relay_retry_and_records_one_notification(_app: Application) -> laravel::Result<()> {
    let donor = account(DONOR, "donor", true).await?;
    let member = account(BENEFICIARY, "beneficiary", true).await?;
    let product = offer(&donor, address(&donor).await?, "Job test", 1, 0).await?;
    db::query!(
        "INSERT INTO cart_items (user_id, produto_id, amount, name_product)
         VALUES ({member.id}, {product}, 1, 'Job test')"
    )
    .insert()
    .await?;
    let id = reserve(member.id, laravel::str::uuid()).await?;
    let event_id = db::query!(
        "SELECT event_id::text FROM outbox WHERE event_type = 'redoaali.reservation.created'
         AND payload->>'reservation_id' = CAST({id} AS text) AND published_at IS NULL"
    )
    .scalar::<String>()
    .await?
    .or_abort(500)?;

    let broker = Broker::connect(laravel::config().section::<Nats>()).await?;
    broker.provision().await?;
    let first = broker.relay().await?;
    assert_eq!((first.published, first.duplicates), (3, 0));

    for expected_new_notifications in [1, 0] {
        let reset = db::query!("UPDATE outbox SET published_at = NULL WHERE event_id = CAST({event_id} AS uuid)")
            .update()
            .await?;
        assert_eq!(reset, 1);
        let retry = broker.relay().await?;
        assert_eq!((retry.published, retry.duplicates), (0, 1));
        assert_eq!(broker.work().await?, expected_new_notifications);
    }
    let receipt = db::query!(
        "SELECT count(*) FROM job_receipts WHERE event_id = CAST({event_id} AS uuid)
         AND event_type = 'redoaali.reservation.created'"
    )
    .scalar::<i64>()
    .await?;
    assert_eq!(receipt, Some(1));
    verify_dead_letter(&broker).await?;
    Ok(())
}

async fn verify_dead_letter(broker: &Broker) -> laravel::Result<()> {
    let config = laravel::config();
    let settings = config.section::<Nats>();
    let (Some(user), Some(password)) = (&settings.user, &settings.password) else {
        return Err(laravel::Error::msg(
            "A dedicated JetStream broker is required for the tests.",
        ));
    };
    let client = async_nats::ConnectOptions::with_user_and_password(user.clone(), password.clone())
        .connect(&settings.url)
        .await
        .map_err(|_| laravel::Error::msg("Could not connect to the test broker."))?;
    let jetstream = async_nats::jetstream::new(client);
    let stream = jetstream
        .get_stream("REDOAALI_JOBS")
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let consumer = "redoaali-jobs";
    let fast = pull::Config {
        durable_name: Some(consumer.into()),
        ack_policy: AckPolicy::Explicit,
        max_deliver: 5,
        backoff: vec![Duration::from_millis(100); 5],
        max_ack_pending: 32,
        ..Default::default()
    };
    stream
        .update_consumer(fast.clone())
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let delivery = run_dead_letter(broker, &jetstream).await;
    stream
        .update_consumer(pull::Config {
            backoff: [10, 30, 120, 300, 600].map(Duration::from_secs).to_vec(),
            ..fast
        })
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    delivery
}

async fn run_dead_letter(broker: &Broker, jetstream: &async_nats::jetstream::Context) -> laravel::Result<()> {
    let id = laravel::str::uuid().to_string();
    let mut headers = async_nats::HeaderMap::new();
    headers.insert("Nats-Msg-Id", id.as_str());
    let ack = jetstream
        .publish_with_headers("redoaali.jobs.admin-digest", headers, "invalid test envelope".into())
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let sequence = i64::try_from(ack.sequence).map_err(|error| laravel::Error::msg(error.to_string()))?;
    tokio::time::timeout(Duration::from_secs(12), async {
        loop {
            broker.work().await?;
            let recorded = db::query!("SELECT count(*) FROM dead_letter_receipts WHERE stream_sequence = {sequence}")
                .scalar::<i64>()
                .await?;
            if recorded == Some(1) {
                return Ok::<_, laravel::Error>(());
            }
        }
    })
    .await
    .map_err(|_| laravel::Error::msg("The five failed job deliveries did not produce a dead letter."))??;
    let report = broker.relay().await?;
    assert_eq!(report.published, 1);
    let events = jetstream
        .get_stream("REDOAALI_EVENTS")
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let message = events
        .get_last_raw_message_by_subject("redoaali.jobs.dead-letter")
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let envelope: Value =
        serde_json::from_slice(&message.payload).map_err(|error| laravel::Error::msg(error.to_string()))?;
    assert_eq!(envelope["payload"]["stream_sequence"], sequence);
    assert_eq!(envelope["payload"]["delivery_attempts"], 5);
    Ok(())
}
