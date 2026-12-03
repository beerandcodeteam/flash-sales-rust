use std::time::Duration;

use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::config::checkout::Checkout;
use crate::models::Order;

#[model]
pub struct Event {
    pub id: i64,
    pub name: String,
    pub price_cents: u32,
    pub total_tickets: u32,
    pub remaining_tickets: u32,
    /// Set by the benchmark reset to override `PAYMENT_LATENCY_MS` for this event.
    pub payment_latency_ms: Option<u32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub orders: HasMany<Order>,
}

impl Event {
    pub const FLASH_SALE_ID: i64 = 1;
    pub const DEFAULT_NAME: &str = "Beer and Code Conf 2027";
    pub const DEFAULT_PRICE_CENTS: u32 = 15000;
    pub const DEFAULT_TOTAL_TICKETS: u32 = 1000;

    /// How long the simulated payment takes for this event.
    pub fn payment_latency(&self) -> Duration {
        let millis = self
            .payment_latency_ms
            .map_or_else(|| laravel::config().section::<Checkout>().payment_latency_ms, u64::from);

        Duration::from_millis(millis)
    }
}

#[factory(Event)]
pub struct EventFactory;

impl EventFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Event> {
        create!(Event {
            name: Event::DEFAULT_NAME,
            price_cents: Event::DEFAULT_PRICE_CENTS,
            total_tickets: Event::DEFAULT_TOTAL_TICKETS,
            remaining_tickets: Event::DEFAULT_TOTAL_TICKETS,
        })
    }
}
