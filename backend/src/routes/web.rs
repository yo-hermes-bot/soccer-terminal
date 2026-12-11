use laravel::prelude::*;

use crate::http::handlers::terminal;

pub fn routes(route: &mut Router) {
    route.get("/", terminal::markets::index);
    route.get("/trade", terminal::trade::show);
    route.get("/positions", terminal::positions::index);
    route.get("/trades", terminal::trades::index);

    route.fallback(async || laravel::abort(404));
}
