use app::models::{Event, Order};
use app::seeders;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const INVALID_TOTAL: &str = "O total de ingressos deve ser um número inteiro maior ou igual a zero.";

fn checkout(email: &str) -> Value {
    json!({ "event_id": Event::FLASH_SALE_ID, "email": email, "quantity": 2 })
}

async fn sell_some_tickets(app: &Application) -> laravel::Result<()> {
    for email in ["ana@exemplo.com", "bia@exemplo.com"] {
        app.post("/api/checkout").json(checkout(email)).await.assert_created();
    }
    let mut event = Event::find_or_fail(Event::FLASH_SALE_ID).await?;
    update!(event { remaining_tickets: 3 }).await?;

    Ok(())
}

#[laravel::test]
async fn reset_without_body_restores_seed_default(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    sell_some_tickets(&app).await?;

    app.post("/api/admin/reset")
        .await
        .assert_ok()
        .assert_exact_json(json!({ "event_id": 1, "total_tickets": 1000, "remaining_tickets": 1000 }));

    assert_eq!(Order::query().count().await?, 0);
    let event = Event::find_or_fail(Event::FLASH_SALE_ID).await?;
    assert_eq!((event.total_tickets, event.remaining_tickets), (1000, 1000));
    assert_eq!(event.name, Event::DEFAULT_NAME);
    assert_eq!(event.price_cents, Event::DEFAULT_PRICE_CENTS);

    Ok(())
}

#[laravel::test]
async fn reset_with_empty_object_restores_seed_default(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    sell_some_tickets(&app).await?;

    for body in [json!({}), json!({ "total_tickets": null })] {
        app.post("/api/admin/reset")
            .json(body)
            .await
            .assert_ok()
            .assert_exact_json(json!({ "event_id": 1, "total_tickets": 1000, "remaining_tickets": 1000 }));
    }

    assert_eq!(Order::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn reset_with_total_tickets_sets_both_fields(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    sell_some_tickets(&app).await?;

    app.post("/api/admin/reset")
        .json(json!({ "total_tickets": 500 }))
        .await
        .assert_ok()
        .assert_exact_json(json!({ "event_id": 1, "total_tickets": 500, "remaining_tickets": 500 }));

    app.get("/api/events/1/stats")
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "event_id": 1,
            "total_tickets": 500,
            "sold_tickets": 0,
            "orders_count": 0,
            "remaining_tickets": 500,
        }));

    let event = Event::find_or_fail(Event::FLASH_SALE_ID).await?;
    assert_eq!(event.name, Event::DEFAULT_NAME);
    assert_eq!(event.price_cents, Event::DEFAULT_PRICE_CENTS);

    Ok(())
}

#[laravel::test]
async fn reset_accepts_zero(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/admin/reset")
        .json(json!({ "total_tickets": 0 }))
        .await
        .assert_ok()
        .assert_exact_json(json!({ "event_id": 1, "total_tickets": 0, "remaining_tickets": 0 }));

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com"))
        .await
        .assert_status(409)
        .assert_json_path("error", "sold_out");
}

#[laravel::test]
async fn reset_rejects_negative_total(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    sell_some_tickets(&app).await?;

    app.post("/api/admin/reset")
        .json(json!({ "total_tickets": -1 }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Os dados informados são inválidos.",
            "errors": { "total_tickets": [INVALID_TOTAL] },
        }));

    assert_eq!(Order::query().count().await?, 2);
    let event = Event::find_or_fail(Event::FLASH_SALE_ID).await?;
    assert_eq!((event.total_tickets, event.remaining_tickets), (1000, 3));

    Ok(())
}

#[laravel::test]
async fn reset_rejects_non_integer_total(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    sell_some_tickets(&app).await?;

    for total_tickets in [json!("abc"), json!(10.5), json!("10")] {
        app.post("/api/admin/reset")
            .json(json!({ "total_tickets": total_tickets }))
            .await
            .assert_unprocessable()
            .assert_exact_json(json!({
                "message": "Os dados informados são inválidos.",
                "errors": { "total_tickets": [INVALID_TOTAL] },
            }));
    }

    assert_eq!(Order::query().count().await?, 2);
    assert_eq!(Event::find_or_fail(Event::FLASH_SALE_ID).await?.remaining_tickets, 3);

    Ok(())
}

#[laravel::test]
async fn reset_allows_same_email_to_buy_again(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com"))
        .await
        .assert_created();

    app.post("/api/admin/reset").await.assert_ok();

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com"))
        .await
        .assert_created();
}

#[laravel::test]
async fn reset_requires_no_authentication(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/admin/reset")
        .json(json!({ "total_tickets": 100 }))
        .await
        .assert_ok()
        .assert_json_path("event_id", 1);
}
