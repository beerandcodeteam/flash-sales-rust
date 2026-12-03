use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::Serializer;

use crate::models::Event;

#[model]
pub struct Order {
    pub id: i64,
    pub event_id: i64,
    pub email: String,
    pub quantity: u8,
    pub total_cents: u32,
    #[serde(serialize_with = "whole_seconds")]
    pub created_at: Timestamp,
    #[serde(serialize_with = "whole_seconds")]
    pub updated_at: Timestamp,

    #[belongs_to]
    pub event: BelongsTo<Event>,
}

// The API contract exposes timestamps as `2026-12-02T12:00:00Z`, without the stored microseconds...
fn whole_seconds<S: Serializer>(timestamp: &Timestamp, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(&format_args!("{timestamp:.0}"))
}

#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Order> {
        let quantity: u8 = fake.number(1..=4);

        create!(Order {
            event: Event::factory(),
            email: fake.unique().email(),
            quantity,
            total_cents: u32::from(quantity) * Event::DEFAULT_PRICE_CENTS,
        })
    }
}
