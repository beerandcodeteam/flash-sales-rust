use std::time::Duration;

use laravel::config::database::Database;
use laravel::config::{self, Env};
use laravel::db::sqlx::{AssertSqlSafe, SqlSafeStr};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    let acquire_timeout = env.get::<u64>("DB_ACQUIRE_TIMEOUT");
    let lock_wait_timeout = env.get::<u32>("DB_LOCK_WAIT_TIMEOUT");

    if let Some(connection) = database.connections.get_mut(&database.default) {
        if let Some(seconds) = acquire_timeout {
            connection.acquire_timeout = Duration::from_secs(seconds).into();
        }
        if let Some(seconds) = lock_wait_timeout {
            let sql = format!("SET SESSION innodb_lock_wait_timeout = {seconds}");
            connection.init_sql.push(AssertSqlSafe(sql).into_sql_str());
        }
    }

    database
}
