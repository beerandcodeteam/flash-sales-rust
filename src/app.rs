use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use laravel::{Application, inertia, model};
use serde_json::json;

use crate::actions::checkout::CheckoutError;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

// The API contract fixes this message in every stack, instead of the framework's first-error summary...
const INVALID_INPUT_MESSAGE: &str = "Os dados informados são inválidos.";

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            // Nginx on the same host terminates TLS in production.
            middleware.trust_proxies(["127.0.0.1"]);

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
        .with_errors(|errors, _| {
            errors.render(|invalid: &InvalidInput, request, status| {
                if !request.expects_json() {
                    return None;
                }

                let body = json!({ "message": INVALID_INPUT_MESSAGE, "errors": invalid });

                Some((status, Json(body)).into_response())
            });

            errors.render(|error: &CheckoutError, _, status| {
                let body = json!({ "message": error.to_string(), "error": error.code() });

                Some((status, Json(body)).into_response())
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
