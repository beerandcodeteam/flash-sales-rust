use laravel::prelude::*;

use crate::http::handlers::checkout_page;

pub fn routes(route: &mut Router) {
    route.get("/", checkout_page::show);
    route.fallback(async || laravel::abort(404));
}
