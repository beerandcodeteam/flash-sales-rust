use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn checkout_page_renders_with_event_props(app: Application) {
    app.seed(seeders::database).await;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Checkout")
        .equals("event.id", 1)
        .equals("event.name", "Beer and Code Conf 2027")
        .equals("event.price_cents", 15000)
        .missing("event.remaining_tickets");
}

fn checkout_source() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/js/pages/Checkout.tsx")).unwrap()
}

#[test]
fn checkout_page_composes_the_design_board() {
    let page = checkout_source();

    for expected in [
        "<CheckoutLayout",
        "tracking-[0.08em] text-accent uppercase",
        "animate-[pulse_1.2s_ease-in-out_infinite] rounded-full bg-accent",
        "Venda relâmpago",
        "<h1 className=\"m-0 font-display text-display font-bold\">{event.name}</h1>",
        "<StockCounter",
        "Garanta seu ingresso",
        "Preço unitário",
        "formatBRL(event.price_cents)",
        "<form noValidate",
        "<EmailField",
        "<QuantitySelector",
        "border-t border-border pt-4",
        "{quantity} × {price}",
        "<BuyButton",
        "Pagamento simulado · um pedido por e-mail",
    ] {
        assert!(page.contains(expected), "Checkout page is missing `{expected}`");
    }
}

#[test]
fn checkout_page_drops_the_date_and_location_line() {
    let page = checkout_source();

    assert!(!page.contains("[Data e horário]"));
    assert!(!page.contains("[Local]"));
    assert!(!page.contains("<rect x=\"3\" y=\"4\""), "calendar icon is gone");
}

#[test]
fn checkout_page_polls_stats_every_second_without_overlap() {
    let page = checkout_source();

    for expected in [
        "const POLL_INTERVAL_MS = 1000;",
        "fetch(`/api/events/${eventId}/stats`",
        "if (inFlight) {",
        "timer = setTimeout(poll, POLL_INTERVAL_MS);",
        "} finally {",
        "active = false;\n            clearTimeout(timer);",
        "remaining={stats?.remaining_tickets ?? 0}",
        "total={stats?.total_tickets ?? 0}",
        "sold={stats?.sold_tickets ?? 0}",
        "stats.remaining_tickets <= 0",
        "'sold-out'",
    ] {
        assert!(page.contains(expected), "Checkout polling is missing `{expected}`");
    }
    assert!(
        !page.contains("setInterval"),
        "polling chains setTimeout after each response"
    );
    assert!(
        !page.contains("fetch(`/api/events/${eventId}`"),
        "polls /stats, not the event contract"
    );
}

#[laravel::test]
async fn the_polled_stats_endpoint_reflects_a_reset(app: Application) {
    app.seed(seeders::database).await;

    app.post("/api/admin/reset")
        .json(serde_json::json!({ "total_tickets": 7 }))
        .await
        .assert_ok();

    app.get("/api/events/1/stats")
        .await
        .assert_ok()
        .assert_json_path("total_tickets", 7)
        .assert_json_path("remaining_tickets", 7)
        .assert_json_path("sold_tickets", 0);
}

#[test]
fn checkout_page_submits_the_order_and_maps_every_response() {
    let page = checkout_source();

    for expected in [
        "<form noValidate onSubmit={submit}",
        "fetch('/api/checkout', {\n            method: 'POST',",
        "Accept: 'application/json', 'Content-Type': 'application/json'",
        "JSON.stringify(order)",
        "placeOrder({ event_id: event.id, email, quantity })",
        "response.status === 201",
        "kind: 'success', orderId: placed.id, quantity: placed.quantity, email: placed.email",
        "response.status === 409",
        "conflict.error === 'conflict' ? { kind: 'conflict', message: conflict.message } : { kind: conflict.error }",
        "response.status === 422",
        "error={errors.email?.[0]}",
        "error={errors.quantity?.[0]}",
        "{ kind: 'error', status: response.status }",
        "return { feedback: { kind: 'error' }, errors: {} };",
        "setErrors((current) => ({ ...current, email: undefined }));",
        "if (sendingRef.current || soldOut) {",
        "setFeedback(null);\n        setErrors({});",
        "state={sending ? 'sending' : soldOut ? 'sold-out' : 'idle'}",
        "{feedback && <FeedbackMessage feedback={feedback} />}",
        "refresh();",
    ] {
        assert!(page.contains(expected), "Checkout submit is missing `{expected}`");
    }
}

#[test]
fn feedback_message_has_a_generic_error_variant() {
    let feedback = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/resources/js/components/FeedbackMessage.tsx"
    ))
    .unwrap();

    assert!(feedback.contains("{ kind: 'error'; status?: number }"));
    assert!(feedback.contains("'Algo deu errado. Tente novamente em instantes.'"));
    assert!(feedback.contains("{status !== undefined && <StatusBadge status={status} className={tone.badge} />}"));
}
