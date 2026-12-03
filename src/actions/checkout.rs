use std::time::Duration;

use laravel::db;
use laravel::db::sqlx;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::config::checkout::Checkout;
use crate::models::{Event, Order};

#[derive(Debug, thiserror::Error, Status)]
pub enum CheckoutError {
    #[error("Ingressos esgotados.")]
    #[status(409)]
    SoldOut,
    #[error("Este e-mail já comprou para este evento.")]
    #[status(409)]
    AlreadyPurchased,
    #[error("Muita concorrência, tente novamente.")]
    #[status(409)]
    Conflict,
}

impl CheckoutError {
    /// The machine-readable code the API contract sends next to the message.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::SoldOut => "sold_out",
            Self::AlreadyPurchased => "already_purchased",
            Self::Conflict => "conflict",
        }
    }

    /// Maps a database failure from the checkout transaction to its contract outcome, or hands
    /// the error back unchanged when it isn't one the checkout expects.
    pub fn classify(error: laravel::Error) -> Result<Self, laravel::Error> {
        if db::is_unique_violation(&error) {
            return Ok(Self::AlreadyPurchased);
        }
        if db::is_check_violation(&error) {
            return Ok(Self::SoldOut);
        }
        if is_lock_contention(&error) {
            return Ok(Self::Conflict);
        }

        Err(error)
    }
}

// MySQL deadlock (1213), lock wait timeout (1205) and NOWAIT (3572), the same codes that
// `transaction_with_attempts` retries, plus a pool that ran out of connections under load...
fn is_lock_contention(error: &laravel::Error) -> bool {
    match error.downcast_ref::<sqlx::Error>() {
        Some(sqlx::Error::PoolTimedOut) => true,
        Some(sqlx::Error::Database(error)) => error
            .try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>()
            .is_some_and(|error| matches!(error.number(), 1205 | 1213 | 3572)),
        _ => false,
    }
}

/// Buys `quantity` tickets for `email`, holding the event's row lock through the simulated payment.
pub async fn checkout(event_id: i64, email: &str, quantity: u8) -> laravel::Result<Order> {
    let payment_latency = laravel::config().section::<Checkout>().payment_latency_ms;

    db::transaction(async |_| {
        let mut event = Event::query()
            .filter(Event::id.eq(event_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;

        let tickets = u32::from(quantity);
        if event.remaining_tickets < tickets {
            return Err(CheckoutError::SoldOut.into());
        }

        if payment_latency > 0 {
            tokio::time::sleep(Duration::from_millis(payment_latency)).await;
        }

        update!(event { remaining_tickets -= tickets }).await?;

        create!(Order {
            event: &event,
            email,
            quantity,
            total_cents: tickets * event.price_cents,
        })
        .await
    })
    .await
    .map_err(|error| match CheckoutError::classify(error) {
        Ok(outcome) => outcome.into(),
        Err(error) => error,
    })
}
