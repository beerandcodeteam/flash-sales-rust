use app::models::{Event, Order};
use laravel::testing::prelude::*;

#[laravel::test]
async fn event_has_many_orders(_app: Application) -> laravel::Result<()> {
    let event = Event::factory().create().await?;
    Order::factory().count(2).for_(Order::event, &event).create().await?;
    Order::factory().create().await?;

    let orders = event.orders().get().await?;

    assert_eq!(orders.len(), 2);
    assert!(orders.iter().all(|order| order.event_id == event.id));

    Ok(())
}

#[laravel::test]
async fn order_belongs_to_event(_app: Application) -> laravel::Result<()> {
    let event = Event::factory().create().await?;
    let order = Order::factory().for_(Order::event, &event).create().await?;

    let owner = order.event().first_or_fail().await?;

    assert_eq!(owner.id, event.id);
    assert_eq!(owner.name, Event::DEFAULT_NAME);

    Ok(())
}

#[laravel::test]
async fn order_factory_prices_the_order_by_the_event(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;

    assert!((1..=4).contains(&order.quantity));
    assert_eq!(
        order.total_cents,
        u32::from(order.quantity) * Event::DEFAULT_PRICE_CENTS
    );

    Ok(())
}

#[laravel::test]
async fn order_serializes_created_at_as_iso_8601_utc_seconds(app: Application) -> laravel::Result<()> {
    app.travel_to(
        "2026-12-02T12:00:00.789123Z"
            .parse::<laravel::time::Timestamp>()
            .unwrap(),
    );

    let order = Order::factory().create().await?;
    let json = serde_json::to_value(&order).unwrap();

    assert_eq!(json["created_at"], "2026-12-02T12:00:00Z");

    Ok(())
}
