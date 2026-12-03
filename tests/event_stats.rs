use app::models::{Event, Order};
use app::seeders;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn stats_after_seed_are_zeroed(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.get("/api/events/1/stats")
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "event_id": 1,
            "total_tickets": 1000,
            "sold_tickets": 0,
            "orders_count": 0,
            "remaining_tickets": 1000,
        }));

    Ok(())
}

#[laravel::test]
async fn stats_sum_quantities_and_count_orders(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let mut event = Event::find_or_fail(Event::FLASH_SALE_ID).await?;
    for quantity in [2u8, 3, 1] {
        Order::factory()
            .state(move |order, _| {
                order
                    .quantity(quantity)
                    .total_cents(u32::from(quantity) * Event::DEFAULT_PRICE_CENTS)
            })
            .for_(Order::event, &event)
            .create()
            .await?;
    }
    Order::factory().create().await?;
    update!(event { remaining_tickets: 994 }).await?;

    let response = app.get("/api/events/1/stats").await;

    response.assert_ok().assert_exact_json(json!({
        "event_id": 1,
        "total_tickets": 1000,
        "sold_tickets": 6,
        "orders_count": 3,
        "remaining_tickets": 994,
    }));
    let stats = response.json();
    assert_eq!(
        stats["sold_tickets"].as_u64().unwrap() + stats["remaining_tickets"].as_u64().unwrap(),
        stats["total_tickets"].as_u64().unwrap()
    );

    Ok(())
}

#[laravel::test]
async fn stats_unknown_event_returns_404(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.get("/api/events/999/stats").await.assert_not_found();

    Ok(())
}
