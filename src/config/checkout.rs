use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Checkout {
    /// Simulated payment gateway latency held inside the checkout transaction; `0` disables it.
    #[env("PAYMENT_LATENCY_MS", default = 50)]
    pub payment_latency_ms: u64,
}
