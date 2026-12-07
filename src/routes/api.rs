use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::metrics;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/metrics", metrics::index);

    route.fallback(async || laravel::abort(404));
}
