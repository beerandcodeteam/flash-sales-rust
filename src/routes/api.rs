use laravel::prelude::*;

use crate::http::handlers::{event_stats, events};

pub fn routes(route: &mut Router) {
    route.get("/events/{event}", events::show);
    route.get("/events/{event}/stats", event_stats::show);
}
