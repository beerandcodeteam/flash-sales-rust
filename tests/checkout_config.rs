use std::time::Duration;

use app::config::checkout::Checkout;
use laravel::config::database::Database;
use laravel::db;
use laravel::testing::prelude::*;

fn app_without_payment_latency() -> Application {
    app::testing::configure().with_env("PAYMENT_LATENCY_MS", "").create()
}

fn app_with_zero_payment_latency() -> Application {
    app::testing::configure()
        .with_envs([("PAYMENT_LATENCY_MS", "0")])
        .create()
}

#[laravel::test(app = app_without_payment_latency)]
async fn payment_latency_defaults_to_50_ms() {
    assert_eq!(laravel::config().section::<Checkout>().payment_latency_ms, 50);
}

#[laravel::test(app = app_with_zero_payment_latency)]
async fn payment_latency_can_be_zero() {
    assert_eq!(laravel::config().section::<Checkout>().payment_latency_ms, 0);
}

#[test]
fn invalid_payment_latency_refuses_to_start_with_a_clear_message() {
    let result = std::panic::catch_unwind(|| {
        app::testing::configure()
            .with_env("PAYMENT_LATENCY_MS", "fast")
            .create()
    });

    let error = result.expect_err("an invalid latency must not start the app");
    let message = error
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| error.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default();
    assert!(message.contains("PAYMENT_LATENCY_MS"), "{message}");
}

fn app_with_tuned_database() -> Application {
    app::testing::configure()
        .with_envs([("DB_ACQUIRE_TIMEOUT", "3"), ("DB_LOCK_WAIT_TIMEOUT", "7")])
        .create()
}

#[laravel::test(app = app_with_tuned_database)]
async fn database_pool_and_lock_wait_come_from_env() -> laravel::Result<()> {
    let database = laravel::config().section::<Database>().clone();
    let connection = &database.connections[&database.default];

    assert_eq!(connection.acquire_timeout, Duration::from_secs(3));
    assert!(
        connection
            .init_sql
            .iter()
            .any(|sql| sql.as_str() == "SET SESSION innodb_lock_wait_timeout = 7")
    );

    let timeout = db::query!("SELECT @@SESSION.innodb_lock_wait_timeout")
        .scalar::<u64>()
        .await?;
    assert_eq!(timeout, Some(7));

    Ok(())
}
