use laravel::validation::{Field, RuleError, ValidationRule};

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
