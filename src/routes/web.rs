use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{accounts, welcome};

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
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
