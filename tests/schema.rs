use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn events_rejects_negative_remaining_tickets(_app: Application) {
    let id = db::query!(
        "INSERT INTO events (name, price_cents, total_tickets, remaining_tickets) VALUES ('Conf', 15000, 3, 3)"
    )
    .insert()
    .await
    .unwrap()
    .last_insert_id()
    .unwrap()
    .unwrap();

    let error = db::query!("UPDATE events SET remaining_tickets = remaining_tickets - 4 WHERE id = {id}")
        .update()
        .await
        .expect_err("stock must never go negative");

    assert!(
        db::is_check_violation(&error) || error.to_string().contains("out of range"),
        "unexpected error: {error}"
    );

    let remaining = db::query!("SELECT remaining_tickets FROM events WHERE id = {id}")
        .scalar::<u32>()
        .await
        .unwrap();
    assert_eq!(remaining, Some(3));
}

#[laravel::test]
async fn orders_enforce_one_purchase_per_email_per_event(_app: Application) {
    let event = event().await;

    order(event, "fan@example.com").await.unwrap();
    let error = order(event, "fan@example.com")
        .await
        .expect_err("a second order with the same email must fail");

    assert!(db::is_unique_violation(&error), "unexpected error: {error}");
}

#[laravel::test]
async fn orders_unique_email_is_case_insensitive(_app: Application) {
    let event = event().await;

    order(event, "A@B.com").await.unwrap();
    let error = order(event, "a@b.com")
        .await
        .expect_err("the default *_ci collation treats emails case-insensitively");

    assert!(db::is_unique_violation(&error), "unexpected error: {error}");
}

async fn event() -> i64 {
    db::query!("INSERT INTO events (name, price_cents, total_tickets, remaining_tickets) VALUES ('Conf', 15000, 3, 3)")
        .insert()
        .await
        .unwrap()
        .last_insert_id()
        .unwrap()
        .unwrap()
}

async fn order(event: i64, email: &str) -> laravel::Result<()> {
    db::query!("INSERT INTO orders (event_id, email, quantity, total_cents) VALUES ({event}, {email}, 1, 15000)")
        .insert()
        .await
        .map(|_| ())
}
