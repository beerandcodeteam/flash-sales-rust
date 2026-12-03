use std::time::{Duration, Instant};

use app::models::{Event, Order};
use app::seeders;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn app_with_payment_latency() -> Application {
    app::testing::configure().with_env("PAYMENT_LATENCY_MS", "50").create()
}

async fn set_remaining_tickets(remaining_tickets: u32) -> laravel::Result<()> {
    let mut event = Event::find_or_fail(Event::FLASH_SALE_ID).await?;
    update!(event { remaining_tickets }).await?;

    Ok(())
}

async fn remaining_tickets() -> laravel::Result<u32> {
    Ok(Event::find_or_fail(Event::FLASH_SALE_ID).await?.remaining_tickets)
}

async fn orders_count() -> laravel::Result<u64> {
    Order::query().count().await
}

fn checkout(email: &str, quantity: u8) -> Value {
    json!({ "event_id": Event::FLASH_SALE_ID, "email": email, "quantity": quantity })
}

#[laravel::test]
async fn checkout_rejects_invalid_email(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(json!({ "event_id": 1, "email": "ana@", "quantity": 2 }))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.email", json!(["Informe um e-mail válido."]));

    assert_eq!(remaining_tickets().await?, 1000);

    Ok(())
}

#[laravel::test]
async fn checkout_rejects_missing_email(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(json!({ "event_id": 1, "quantity": 2 }))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.email", json!(["Informe um e-mail válido."]));
}

#[laravel::test]
async fn checkout_rejects_quantity_zero(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 0))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.quantity", json!(["A quantidade deve ser entre 1 e 4."]));
}

#[laravel::test]
async fn checkout_rejects_quantity_five(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 5))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.quantity", json!(["A quantidade deve ser entre 1 e 4."]));
}

// The contract only accepts JSON integers, so numeric strings such as "2" are rejected too...
#[laravel::test]
async fn checkout_rejects_non_integer_quantity(app: Application) {
    app.seed(seeders::database).await;

    for quantity in [json!("2"), json!(2.5)] {
        app.post("/api/checkout")
            .json(json!({ "event_id": 1, "email": "ana@exemplo.com", "quantity": quantity }))
            .await
            .assert_unprocessable()
            .assert_json_path("errors.quantity", json!(["A quantidade deve ser entre 1 e 4."]));
    }
}

#[laravel::test]
async fn checkout_rejects_missing_event_id(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(json!({ "email": "ana@exemplo.com", "quantity": 2 }))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.event_id", json!(["Informe um evento válido."]));
}

#[laravel::test]
async fn checkout_validation_message_is_fixed(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(json!({ "event_id": 1, "email": "ana@", "quantity": 9 }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Os dados informados são inválidos.",
            "errors": {
                "email": ["Informe um e-mail válido."],
                "quantity": ["A quantidade deve ser entre 1 e 4."],
            },
        }));

    app.post("/api/checkout")
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Os dados informados são inválidos.",
            "errors": {
                "event_id": ["Informe um evento válido."],
                "email": ["Informe um e-mail válido."],
                "quantity": ["A quantidade deve ser entre 1 e 4."],
            },
        }));
}

#[laravel::test]
async fn checkout_rejects_empty_or_malformed_body_without_5xx(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .header("content-type", "application/json")
        .body("")
        .await
        .assert_unprocessable()
        .assert_json_path("message", "Os dados informados são inválidos.");

    app.post("/api/checkout")
        .header("content-type", "application/json")
        .body("{bad")
        .await
        .assert_status(400);
}

#[laravel::test]
async fn checkout_validation_does_not_touch_stock(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 5))
        .await
        .assert_unprocessable();

    assert_eq!(remaining_tickets().await?, 1000);
    assert_eq!(orders_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn checkout_succeeds_and_returns_order(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let response = app
        .post("/api/checkout")
        .json(json!({ "event_id": 1, "email": "ana@exemplo.com", "quantity": 2 }))
        .await;

    response
        .assert_created()
        .assert_json_path("event_id", 1)
        .assert_json_path("email", "ana@exemplo.com")
        .assert_json_path("quantity", 2)
        .assert_json_path("total_cents", 30000);
    let order = response.json();
    let mut keys: Vec<&str> = order.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["created_at", "email", "event_id", "id", "quantity", "total_cents"]
    );
    let created_at = order["created_at"].as_str().unwrap();
    assert!(is_utc_whole_seconds(created_at), "{created_at}");
    let stored = Order::find_or_fail(order["id"].as_i64().unwrap()).await?;
    assert_eq!(stored.email, "ana@exemplo.com");

    Ok(())
}

#[laravel::test]
async fn checkout_decrements_stock(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 2))
        .await
        .assert_created();

    app.get("/api/events/1")
        .await
        .assert_ok()
        .assert_json_path("remaining_tickets", 998);
    assert_eq!(orders_count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn checkout_sold_out_returns_409(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    set_remaining_tickets(0).await?;

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 1))
        .await
        .assert_status(409)
        .assert_exact_json(json!({ "message": "Ingressos esgotados.", "error": "sold_out" }));

    assert_eq!(orders_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn checkout_insufficient_stock_is_not_partial(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    set_remaining_tickets(1).await?;

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 2))
        .await
        .assert_status(409)
        .assert_json_path("error", "sold_out");

    assert_eq!(remaining_tickets().await?, 1);
    assert_eq!(orders_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn checkout_exact_last_tickets_succeeds(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    set_remaining_tickets(4).await?;

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 4))
        .await
        .assert_created();

    assert_eq!(remaining_tickets().await?, 0);

    Ok(())
}

#[laravel::test]
async fn checkout_unknown_event_returns_404(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(json!({ "event_id": 999, "email": "ana@exemplo.com", "quantity": 1 }))
        .await
        .assert_not_found();

    assert_eq!(orders_count().await?, 0);

    Ok(())
}

#[laravel::test(app = app_with_payment_latency)]
async fn checkout_waits_payment_latency(app: Application) {
    app.seed(seeders::database).await;

    let started = Instant::now();
    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 1))
        .await
        .assert_created();

    assert!(started.elapsed() >= Duration::from_millis(50));
}

#[laravel::test]
async fn checkout_skips_payment_latency_when_zero(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(checkout("warmup@exemplo.com", 1))
        .await
        .assert_created();

    let started = Instant::now();
    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 1))
        .await
        .assert_created();

    assert!(started.elapsed() < Duration::from_millis(50), "{:?}", started.elapsed());
}

fn is_utc_whole_seconds(timestamp: &str) -> bool {
    let bytes = timestamp.as_bytes();
    let digit_positions = [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18];

    bytes.len() == 20
        && digit_positions.iter().all(|&i| bytes[i].is_ascii_digit())
        && [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':'), (19, b'Z')]
            .iter()
            .all(|&(i, c)| bytes[i] == c)
}

#[laravel::test]
async fn checkout_same_email_twice_returns_409(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 2))
        .await
        .assert_created();

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 1))
        .await
        .assert_status(409)
        .assert_exact_json(json!({
            "message": "Este e-mail já comprou para este evento.",
            "error": "already_purchased",
        }));
}

#[laravel::test]
async fn checkout_duplicate_rolls_back_stock(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 3))
        .await
        .assert_created();
    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 2))
        .await
        .assert_status(409)
        .assert_json_path("error", "already_purchased");

    assert_eq!(remaining_tickets().await?, 1000 - 3);
    assert_eq!(orders_count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn checkout_duplicate_email_is_case_insensitive(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.post("/api/checkout")
        .json(checkout("ana@exemplo.com", 1))
        .await
        .assert_created();
    app.post("/api/checkout")
        .json(checkout("Ana@Exemplo.com", 1))
        .await
        .assert_status(409)
        .assert_json_path("error", "already_purchased");

    assert_eq!(orders_count().await?, 1);

    Ok(())
}

// Each test runs inside one never-committed transaction, so these requests share its connection
// and the row lock can't make them wait on each other here. The test still checks the invariant
// (no 5xx, no oversell, stock and orders agree); Phase 8 proves the lock against a real server...
#[laravel::test]
async fn concurrent_checkouts_never_oversell(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    set_remaining_tickets(5).await?;

    let emails: Vec<String> = (1..=20).map(|n| format!("comprador{n}@exemplo.com")).collect();
    let responses = futures::future::join_all(
        emails
            .iter()
            .map(|email| app.post("/api/checkout").json(checkout(email, 1)).into_future()),
    )
    .await;

    let statuses: Vec<u16> = responses.iter().map(|response| response.status().as_u16()).collect();
    assert!(
        statuses.iter().all(|status| matches!(status, 201 | 409)),
        "{statuses:?}"
    );
    assert_eq!(
        statuses.iter().filter(|&&status| status == 201).count(),
        5,
        "{statuses:?}"
    );
    assert_eq!(remaining_tickets().await?, 0);
    assert_eq!(orders_count().await?, 5);

    Ok(())
}
