use app::actions::checkout::CheckoutError;
use app::models::Order;
use laravel::db;
use laravel::db::sqlx;
use laravel::testing::prelude::*;

async fn mysql_error(sql: &'static str) -> laravel::Error {
    db::default_connection()
        .expect("default connection")
        .query(sql)
        .unprepared()
        .await
        .expect_err("the statement must fail")
}

async fn signal(errno: u16) -> laravel::Error {
    let sql = match errno {
        1213 => "SIGNAL SQLSTATE '40001' SET MYSQL_ERRNO = 1213, MESSAGE_TEXT = 'Deadlock'",
        1205 => "SIGNAL SQLSTATE 'HY000' SET MYSQL_ERRNO = 1205, MESSAGE_TEXT = 'Lock wait timeout'",
        3572 => "SIGNAL SQLSTATE 'HY000' SET MYSQL_ERRNO = 3572, MESSAGE_TEXT = 'NOWAIT'",
        3819 => "SIGNAL SQLSTATE 'HY000' SET MYSQL_ERRNO = 3819, MESSAGE_TEXT = 'Check violated'",
        _ => unreachable!("no signal for {errno}"),
    };

    mysql_error(sql).await
}

fn classify(error: laravel::Error) -> Option<String> {
    CheckoutError::classify(error)
        .ok()
        .map(|outcome| outcome.code().to_owned())
}

#[laravel::test]
async fn checkout_error_classification_maps_lock_errors_to_conflict(_app: Application) -> laravel::Result<()> {
    assert_eq!(classify(signal(1213).await).as_deref(), Some("conflict"));
    assert_eq!(classify(signal(1205).await).as_deref(), Some("conflict"));
    assert_eq!(classify(signal(3572).await).as_deref(), Some("conflict"));
    assert_eq!(
        classify(laravel::Error::from(sqlx::Error::PoolTimedOut)).as_deref(),
        Some("conflict")
    );

    let order = Order::factory().create().await?;
    let duplicate = Order::factory()
        .state(move |new, _| new.event_id(order.event_id).email(order.email.clone()))
        .create()
        .await
        .expect_err("the unique index must reject the duplicate");
    assert_eq!(classify(duplicate).as_deref(), Some("already_purchased"));

    assert_eq!(classify(signal(3819).await).as_deref(), Some("sold_out"));

    let missing_table = mysql_error("SELECT * FROM missing_table").await;
    let passed_through = CheckoutError::classify(missing_table).expect_err("not a checkout outcome");
    assert!(passed_through.status().is_server_error());
    assert!(CheckoutError::classify(mysql_error("SELEC 1").await).is_err());

    Ok(())
}
