use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::terminal;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/terminal/orderbook", terminal::order_book::show);
}
