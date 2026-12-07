use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{accounts, addresses, donor_reservations, products, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/sobre", welcome::about);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", accounts::login);
        route
            .post("/login", accounts::sign_in)
            .middleware(Throttle::per_minute(10));
        route.get("/cadastrar", accounts::register);
        route
            .post("/cadastrar", accounts::store)
            .middleware(Throttle::per_minute(5));
    });
    route.middleware(Authenticate).group(|route| {
        route.post("/logout", accounts::logout);
        route.get("/perfil", accounts::profile);
        route.patch("/perfil", accounts::update);
        route.get("/enderecos", addresses::index);
        route.post("/enderecos", addresses::store);
        route.get("/enderecos/{id}", addresses::edit);
        route.patch("/enderecos/{id}", addresses::update);
        route.delete("/enderecos/{id}", addresses::destroy);
        route.get("/produtos", products::index);
        route.get("/cadastrarprodutos", products::create);
        route.post("/cadastrarprodutos", products::store);
        route.get("/produtos/{id}", products::edit);
        route.patch("/produtos/{id}", products::update);
        route.delete("/produtos/{id}", products::destroy);
        route.get("/quemreservou", donor_reservations::index);
        route.get("/quemreservou/{id}", donor_reservations::show);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
