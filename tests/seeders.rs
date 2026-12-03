use app::models::{Event, Order};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn database_seeder_creates_the_flash_sale_event(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let event = Event::find_or_fail(Event::FLASH_SALE_ID).await?;

    assert_eq!(event.name, "Beer and Code Conf 2027");
    assert_eq!(event.price_cents, 15000);
    assert_eq!(event.total_tickets, 1000);
    assert_eq!(event.remaining_tickets, 1000);
    assert_eq!(Event::query().count().await?, 1);
    assert_eq!(Order::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn database_seeder_is_idempotent(_app: Application) -> laravel::Result<()> {
    seeders::database().await?;
    seeders::database().await?;

    assert_eq!(Event::query().count().await?, 1);
    assert_eq!(Event::find_or_fail(Event::FLASH_SALE_ID).await?.total_tickets, 1000);

    Ok(())
}
