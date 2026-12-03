use laravel::prelude::*;

use crate::http::handlers::{checkouts, event_stats, events, resets};

pub fn routes(route: &mut Router) {
    route.get("/events/{event}", events::show);
    route.get("/events/{event}/stats", event_stats::show);
    route.post("/checkout", checkouts::store);
    route.post("/admin/reset", resets::store);
}
