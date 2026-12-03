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
}

#[derive(Serialize)]
pub struct ResetEvent {
    event_id: i64,
    total_tickets: u32,
    remaining_tickets: u32,
}

pub async fn store(Valid(input): Valid<ResetRequest>) -> laravel::Result<Json<ResetEvent>> {
    let total_tickets = input.total_tickets.unwrap_or(Event::DEFAULT_TOTAL_TICKETS);

    // `DELETE` rather than `TRUNCATE`: MySQL commits a `TRUNCATE` implicitly, outside the transaction.
    let event = db::transaction(async |_| {
        Order::query().delete().await?;

        let mut event = Event::find_or_fail(Event::FLASH_SALE_ID).await?;
        update!(event {
            total_tickets,
            remaining_tickets: total_tickets,
        })
        .await?;

        Ok(event)
    })
    .await?;

    Ok(Json(ResetEvent {
        event_id: event.id,
        total_tickets: event.total_tickets,
        remaining_tickets: event.remaining_tickets,
    }))
}
