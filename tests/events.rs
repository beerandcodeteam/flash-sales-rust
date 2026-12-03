use app::models::Event;
use app::seeders;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn show_event_returns_public_contract(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.get("/api/events/1").await.assert_ok().assert_exact_json(json!({
        "id": 1,
        "name": "Beer and Code Conf 2027",
        "price_cents": 15000,
        "remaining_tickets": 1000,
    }));

    Ok(())
}

#[laravel::test]
async fn show_event_reflects_remaining_tickets(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let mut event = Event::find_or_fail(Event::FLASH_SALE_ID).await?;
    update!(event { remaining_tickets: 37 }).await?;

    app.get("/api/events/1")
        .await
        .assert_ok()
        .assert_json_path("remaining_tickets", 37);

    Ok(())
}

#[laravel::test]
async fn show_unknown_event_returns_404(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.get("/api/events/999").await.assert_not_found();
    app.get("/api/events/abc").await.assert_not_found();

    Ok(())
}
