use laravel::http::Created;
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde::Serialize;

use crate::actions::checkout;
use crate::models::Order;

#[laravel::input]
#[validate(anyone)]
pub struct CheckoutRequest {
    #[validate(
        bail,
        required.message("Informe um evento válido."),
        JsonInteger.message("Informe um evento válido."),
        invalid = "Informe um evento válido."
    )]
    pub event_id: i64,
    #[validate(
        bail,
        required.message("Informe um e-mail válido."),
        email.message("Informe um e-mail válido."),
        max_length(255).message("Informe um e-mail válido."),
        invalid = "Informe um e-mail válido."
    )]
    pub email: String,
    #[validate(
        bail,
        required.message("A quantidade deve ser entre 1 e 4."),
        JsonInteger.message("A quantidade deve ser entre 1 e 4."),
        between(1, 4).message("A quantidade deve ser entre 1 e 4."),
        invalid = "A quantidade deve ser entre 1 e 4."
    )]
    pub quantity: u8,
}

#[derive(Serialize)]
pub struct PlacedOrder {
    id: i64,
    event_id: i64,
    email: String,
    quantity: u8,
    total_cents: u32,
    created_at: String,
}

impl From<Order> for PlacedOrder {
    fn from(order: Order) -> Self {
        Self {
            id: order.id,
            event_id: order.event_id,
            created_at: format!("{:.0}", order.created_at),
            email: order.email,
            quantity: order.quantity,
            total_cents: order.total_cents,
        }
    }
}

pub async fn store(Valid(input): Valid<CheckoutRequest>) -> laravel::Result<Created<PlacedOrder>> {
    let order = checkout::checkout(input.event_id, &input.email, input.quantity).await?;

    Ok(Created(order.into()))
}

/// Rejects numbers sent as text, such as `"2"`: the API contract only accepts JSON integers.
pub struct JsonInteger;

impl ValidationRule for JsonInteger {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(_) => Err(field.reject("The :attribute field must be an integer.")),
            None => Ok(()),
        }
    }
}
