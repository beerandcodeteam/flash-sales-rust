use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::Event;

#[derive(Serialize)]
pub struct CheckoutEvent {
    id: i64,
    name: String,
    price_cents: u32,
}

pub async fn show() -> laravel::Result<Page> {
    let event = Event::find_or_fail(Event::FLASH_SALE_ID).await?;
    let event = CheckoutEvent {
        id: event.id,
        name: event.name,
        price_cents: event.price_cents,
    };

    Ok(inertia::render("Checkout", props! { event }))
}
