use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Event, Order};

#[derive(Serialize)]
pub struct EventStats {
    event_id: i64,
    total_tickets: u32,
    sold_tickets: i64,
    orders_count: u64,
    remaining_tickets: u32,
}

pub async fn show(event: Event) -> laravel::Result<Json<EventStats>> {
    let orders = Order::query().filter(Order::event_id.eq(event.id));
    let sold_tickets: Option<i64> = orders.clone().sum(Order::quantity).await?;
    let orders_count = orders.count().await?;

    Ok(Json(EventStats {
        event_id: event.id,
        total_tickets: event.total_tickets,
        sold_tickets: sold_tickets.unwrap_or(0),
        orders_count,
        remaining_tickets: event.remaining_tickets,
    }))
}
