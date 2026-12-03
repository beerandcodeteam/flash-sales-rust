use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Event, Order};
use crate::rules::JsonInteger;

#[laravel::input]
#[validate(anyone)]
pub struct ResetRequest {
    #[validate(
        bail,
        JsonInteger.message("O total de ingressos deve ser um número inteiro maior ou igual a zero."),
        invalid = "O total de ingressos deve ser um número inteiro maior ou igual a zero."
    )]
    pub total_tickets: Option<u32>,
    #[validate(
        bail,
        JsonInteger.message("A latência de pagamento deve ser um número inteiro entre 0 e 10000 ms."),
        between(0, 10_000).message("A latência de pagamento deve ser um número inteiro entre 0 e 10000 ms."),
        invalid = "A latência de pagamento deve ser um número inteiro entre 0 e 10000 ms."
    )]
    pub payment_latency_ms: Option<u32>,
}

#[derive(Serialize)]
pub struct ResetEvent {
    event_id: i64,
    total_tickets: u32,
    remaining_tickets: u32,
    payment_latency_ms: u128,
}

pub async fn store(Valid(input): Valid<ResetRequest>) -> laravel::Result<Json<ResetEvent>> {
    let total_tickets = input.total_tickets.unwrap_or(Event::DEFAULT_TOTAL_TICKETS);
    // Each round states its latency; a reset without it goes back to the configured default.
    let payment_latency_ms = input.payment_latency_ms;

    // `DELETE` rather than `TRUNCATE`: MySQL commits a `TRUNCATE` implicitly, outside the transaction.
    let event = db::transaction(async |_| {
        Order::query().delete().await?;

        let mut event = Event::find_or_fail(Event::FLASH_SALE_ID).await?;
        update!(event {
            total_tickets,
            remaining_tickets: total_tickets,
            payment_latency_ms,
        })
        .await?;

        Ok(event)
    })
    .await?;

    Ok(Json(ResetEvent {
        event_id: event.id,
        total_tickets: event.total_tickets,
        remaining_tickets: event.remaining_tickets,
        payment_latency_ms: event.payment_latency().as_millis(),
    }))
}
