use laravel::db::seeder;
use laravel::model::create;

use crate::models::Event;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    Event::update_or_create(
        Event::id.eq(Event::FLASH_SALE_ID),
        create!(Event {
            name: Event::DEFAULT_NAME,
            price_cents: Event::DEFAULT_PRICE_CENTS,
            total_tickets: Event::DEFAULT_TOTAL_TICKETS,
            remaining_tickets: Event::DEFAULT_TOTAL_TICKETS,
            ..
        }),
    )
    .await?;

    Ok(())
}
