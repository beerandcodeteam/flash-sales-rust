use app::config::checkout::Checkout;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn tests_run_against_an_isolated_copy_of_the_test_database(_app: Application) {
    let database = db::query!("SELECT DATABASE()")
        .scalar::<String>()
        .await
        .unwrap()
        .unwrap_or_default();

    assert!(
        database.starts_with("flashsalesrust_test"),
        "tests touched `{database}` instead of a flashsalesrust_test copy"
    );
}

#[laravel::test]
async fn tests_skip_the_payment_latency_by_default(_app: Application) {
    assert_eq!(laravel::config().section::<Checkout>().payment_latency_ms, 0);
}
