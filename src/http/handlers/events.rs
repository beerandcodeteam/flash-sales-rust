use laravel::prelude::*;
use serde::Serialize;

use crate::models::Event;

#[derive(Serialize)]
pub struct PublicEvent {
    id: i64,
    name: String,
    price_cents: u32,
    remaining_tickets: u32,
}

pub async fn show(event: Event) -> Json<PublicEvent> {
    Json(PublicEvent {
        id: event.id,
        name: event.name,
        price_cents: event.price_cents,
        remaining_tickets: event.remaining_tickets,
    })
}
