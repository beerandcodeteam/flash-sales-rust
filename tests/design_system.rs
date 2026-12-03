//! Static checks for the design base (Phase 3). The frontend has no JS test
//! runner, so these guard the tokens and components the checkout page relies on.

use std::fs;
use std::path::{Path, PathBuf};

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("could not read {path}: {error}"))
}

fn frontend_sources(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(frontend_sources(&path));
        } else if path.extension().is_some_and(|ext| ext == "ts" || ext == "tsx") {
            files.push(path);
        }
    }
    files
}

fn has_hex_color(source: &str) -> bool {
    source.match_indices('#').any(|(index, _)| {
        let digits: String = source[index + 1..]
            .chars()
            .take_while(char::is_ascii_hexdigit)
            .collect();
        matches!(digits.len(), 3 | 6 | 8)
            && !source[index + 1 + digits.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_' || c == '{')
    })
}

#[test]
fn every_design_color_is_a_named_theme_token() {
    let css = read("resources/css/app.css").to_lowercase();

    for (token, value) in [
        ("background", "#0e0f12"),
        ("surface", "#16181d"),
        ("elevated", "#1e2128"),
        ("foreground", "#f3f3ef"),
        ("foreground-secondary", "#a3a8b3"),
        ("foreground-tertiary", "#8a909b"),
        ("foreground-muted", "#6f7580"),
        ("foreground-soft", "#c9cdd4"),
        ("on-accent", "#14110a"),
        ("accent", "#ffb020"),
        ("accent-hover", "#ffc85c"),
        ("success", "#5ee0a8"),
        ("success-surface", "#10241b"),
        ("success-border", "#2d6a4f"),
        ("alert", "#ff8a6b"),
        ("alert-bar", "#ff7a59"),
        ("alert-surface", "#26170f"),
        ("alert-border", "#6b3a24"),
        ("border", "#2a2e37"),
        ("border-strong", "#3a3f4a"),
    ] {
        assert!(
            css.contains(&format!("--color-{token}: {value};")),
            "missing token --color-{token}: {value}"
        );
    }
}

#[test]
fn theme_defines_keyframes_focus_ring_placeholder_and_body_colors() {
    let css = read("resources/css/app.css");

    assert!(css.contains("@keyframes pulse"));
    assert!(css.contains("@keyframes spin"));
    assert!(css.contains("outline: 2px solid var(--color-accent);"));
    assert!(css.contains("outline-offset: 2px;"));
    assert!(css.contains("input::placeholder"));
    assert!(css.contains("color: var(--color-foreground-muted);"));
    assert!(css.contains("@apply bg-background text-foreground"));
}

#[test]
fn components_use_tokens_instead_of_loose_colors() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/js");

    for file in frontend_sources(&root) {
        let source = fs::read_to_string(&file).unwrap();
        assert!(
            !has_hex_color(&source),
            "{} has a loose hex color; use a theme token",
            file.display()
        );
    }
}

#[test]
fn fonts_are_bundled_locally_through_fontsource() {
    let css = read("resources/css/app.css");
    let package = read("package.json");

    for import in [
        "@fontsource/space-grotesk/700.css",
        "@fontsource/inter/400.css",
        "@fontsource/inter/500.css",
        "@fontsource/inter/600.css",
        "@fontsource/jetbrains-mono/400.css",
        "@fontsource/jetbrains-mono/700.css",
    ] {
        assert!(css.contains(&format!("@import '{import}';")), "missing {import}");
    }
    for dependency in [
        "@fontsource/space-grotesk",
        "@fontsource/inter",
        "@fontsource/jetbrains-mono",
    ] {
        assert!(package.contains(&format!("\"{dependency}\"")), "missing {dependency}");
    }

    assert!(css.contains("--font-display: 'Space Grotesk'"));
    assert!(css.contains("--font-sans: 'Inter'"));
    assert!(css.contains("--font-mono: 'JetBrains Mono'"));
    assert!(css.contains("--text-display: 3.5rem;"), "event title is 56px");
    assert!(css.contains("--text-counter: 6rem;"), "stock counter is 96px");
}

#[test]
fn no_font_is_requested_from_a_cdn() {
    let html = read("resources/views/app.html");
    let css = read("resources/css/app.css");

    for source in [&html, &css] {
        assert!(!source.contains("fonts.googleapis.com"));
        assert!(!source.contains("fonts.gstatic.com"));
        assert!(!source.contains("fonts.bunny.net"));
    }
}

#[test]
fn checkout_layout_matches_the_checkout_board() {
    let layout = read("resources/js/layouts/CheckoutLayout.tsx");

    for expected in [
        "export default function CheckoutLayout",
        "size-9",
        "bg-accent",
        "M13 2 4 14h7l-1 8 9-12h-7l1-8z",
        "font-display text-[19px] font-bold",
        ">Flash Sale<",
        "Rodando em",
        "rounded-full border border-border bg-elevated",
        "font-mono text-[13px] font-bold",
        // The board's 1120px max-width excludes its 32px padding (content-box), hence 1184px here.
        "<main className=\"mx-auto flex max-w-[1184px] flex-wrap items-start gap-8 px-8 pt-4 pb-16\">",
        "<section className=\"flex min-w-0 flex-[999_1_520px]",
        "<aside className=\"flex min-w-0 flex-[1_1_380px]",
    ] {
        assert!(layout.contains(expected), "CheckoutLayout is missing `{expected}`");
    }
    assert!(
        layout.contains(">\n                        Rust\n"),
        "the stack pill shows the fixed text Rust"
    );
}

#[test]
fn stock_counter_handles_the_three_design_states() {
    let stock = read("resources/js/lib/stock.ts");
    let counter = read("resources/js/components/StockCounter.tsx");

    assert!(stock.contains("total > 0 ? Math.round((remaining / total) * 100) : 0"));
    assert!(stock.contains("if (remaining <= 0) {\n        return 'sold-out';"));
    assert!(stock.contains("return pct <= 20 ? 'critical' : 'normal';"));

    for expected in [
        "{ remaining, total, sold }: Props",
        "rounded-[20px] border border-border bg-surface p-7",
        "Ingressos restantes",
        "animate-pulse rounded-full bg-success",
        "ao vivo · atualiza a cada 1s",
        "font-mono text-counter font-bold",
        "font-mono text-2xl text-foreground-secondary\">/ {total}",
        "h-2.5 overflow-hidden rounded-full bg-border",
        "transition-[width] duration-400",
        "{sold} vendidos",
        "{pct}% do estoque",
        "normal: 'text-foreground'",
        "critical: 'text-alert'",
        "'sold-out': 'text-foreground-muted'",
        "normal: 'bg-accent'",
        "critical: 'bg-alert-bar'",
        "state === 'sold-out' ? 0 : pct",
    ] {
        assert!(counter.contains(expected), "StockCounter is missing `{expected}`");
    }
}

#[test]
fn email_field_matches_the_empty_focus_and_error_states() {
    let field = read("resources/js/components/EmailField.tsx");
    let error = read("resources/js/components/FieldError.tsx");
    let badge = read("resources/js/components/StatusBadge.tsx");

    for expected in [
        "E-mail",
        "type=\"email\"",
        "autoComplete=\"email\"",
        "placeholder=\"voce@email.com\"",
        "aria-invalid={error ? 'true' : 'false'}",
        "h-[52px] rounded-xl border bg-background px-4",
        "'border-alert-bar'",
        "focus:border-accent focus:ring-3 focus:ring-accent/20",
        "<FieldError id={errorId} message={error} />",
    ] {
        assert!(field.contains(expected), "EmailField is missing `{expected}`");
    }
    assert!(error.contains("<StatusBadge status={422} className=\"border-alert-border font-bold\" />"));
    assert!(error.contains("text-[13px] text-alert"));
    assert!(badge.contains("rounded-md border px-1.5 py-0.5 font-mono text-[11px]"));
}

#[test]
fn quantity_selector_offers_only_one_to_four_as_pressable_buttons() {
    let selector = read("resources/js/components/QuantitySelector.tsx");

    for expected in [
        "export const QUANTITIES = [1, 2, 3, 4] as const;",
        "export const DEFAULT_QUANTITY: Quantity = 1;",
        "<fieldset",
        "<legend className=\"mb-2 p-0 text-sm font-medium\">Quantidade</legend>",
        "grid grid-cols-4 gap-2",
        "type=\"button\"",
        "aria-pressed={selected}",
        "'border-accent bg-accent text-on-accent'",
        "Até 4 ingressos por e-mail.",
        "{error && (",
        "<FieldError message={error} />",
    ] {
        assert!(selector.contains(expected), "QuantitySelector is missing `{expected}`");
    }
    assert!(
        !selector.contains("tabIndex"),
        "every quantity button stays keyboard focusable"
    );
}

#[test]
fn buy_button_has_default_sending_and_sold_out_states() {
    let button = read("resources/js/components/BuyButton.tsx");

    for expected in [
        "export type BuyButtonState = 'idle' | 'sending' | 'sold-out';",
        "h-14 w-full items-center justify-center rounded-[14px] font-display text-lg font-bold",
        "type=\"submit\"",
        "bg-accent text-on-accent hover:bg-accent-hover",
        "Comprar",
        "aria-busy=\"true\"",
        "opacity-75",
        "className=\"animate-spin\"",
        "Processando compra…",
        "cursor-not-allowed border border-border bg-elevated text-foreground-secondary",
        "Esgotado",
    ] {
        assert!(button.contains(expected), "BuyButton is missing `{expected}`");
    }

    assert_eq!(
        button.matches("type=\"submit\"").count(),
        1,
        "only the default state submits the form"
    );
    assert_eq!(
        button.matches("type=\"button\"\n                disabled").count(),
        2,
        "sending and sold out are disabled non-submit buttons"
    );
}

#[test]
fn feedback_message_covers_every_checkout_outcome() {
    let feedback = read("resources/js/components/FeedbackMessage.tsx");
    let format = read("resources/js/lib/format.ts");

    for expected in [
        "{ kind: 'success'; orderId: number; quantity: number; email: string }",
        "{ kind: 'sold_out' }",
        "{ kind: 'already_purchased' }",
        "{ kind: 'conflict'; message: string }",
        "role: 'status',\n                tone: tones.success,\n                icon: checkIcon,\n                title: 'Compra confirmada',\n                status: 201,",
        "`Pedido #${feedback.orderId} · ${ticketsLabel(feedback.quantity)} para ${feedback.email}`",
        "role: 'alert',\n                tone: tones.neutral,\n                icon: forbiddenIcon,\n                title: 'Ingressos esgotados',\n                status: 409,",
        "'Não há estoque suficiente para essa quantidade.'",
        "role: 'alert',\n                tone: tones.alert,\n                icon: userBlockedIcon,\n                title: 'Este e-mail já comprou',\n                status: 409,",
        "'Cada e-mail pode comprar uma única vez por evento.'",
        "role: 'alert',\n                tone: tones.neutral,\n                icon: forbiddenIcon,\n                title: 'Tente novamente',\n                status: 409,\n                text: feedback.message,",
        "box: 'border-success-border bg-success-surface'",
        "box: 'border-border-strong bg-elevated'",
        "box: 'border-alert-border bg-alert-surface'",
        "<path d=\"m8 12 3 3 5-6\" />",
        "<path d=\"M5.6 5.6l12.8 12.8\" />",
        "<path d=\"M2 21a7 7 0 0 1 14 0M17 8l5 5M22 8l-5 5\" />",
        "<StatusBadge status={status} className={tone.badge} />",
        "text-foreground-soft",
    ] {
        assert!(feedback.contains(expected), "FeedbackMessage is missing `{expected}`");
    }
    assert!(format.contains("quantity === 1 ? '1 ingresso' : `${quantity} ingressos`"));
}

#[test]
fn presentation_helpers_format_brl_from_cents() {
    let format = read("resources/js/lib/format.ts");

    assert!(format.contains("new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' })"));
    assert!(format.contains("export function formatBRL(cents: number): string {\n    return brl.format(cents / 100);"));
}

#[test]
fn contract_types_mirror_the_api_payloads() {
    let api = read("resources/js/lib/api.ts");

    let interface = |name: &str| -> String {
        let start = api
            .find(&format!("export interface {name} {{"))
            .unwrap_or_else(|| panic!("missing interface {name}"));
        let end = start + api[start..].find("\n}").unwrap();
        api[start..end].to_string()
    };
    let fields = |name: &str| -> Vec<String> {
        interface(name)
            .lines()
            .skip(1)
            .map(|line| line.trim().split(':').next().unwrap().trim_end_matches('?').to_string())
            .collect()
    };

    assert_eq!(
        fields("EventPayload"),
        ["id", "name", "price_cents", "remaining_tickets"]
    );
    assert_eq!(
        fields("StatsPayload"),
        [
            "event_id",
            "total_tickets",
            "sold_tickets",
            "orders_count",
            "remaining_tickets"
        ]
    );
    assert_eq!(
        fields("OrderPayload"),
        ["id", "event_id", "email", "quantity", "total_cents", "created_at"]
    );
    assert_eq!(fields("ConflictError"), ["message", "error"]);
    assert!(interface("ConflictError").contains("error: 'sold_out' | 'already_purchased' | 'conflict';"));
    assert_eq!(fields("ValidationError"), ["message", "errors"]);
}
