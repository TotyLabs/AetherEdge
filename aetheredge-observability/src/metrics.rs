use prometheus::{Counter, Histogram, IntGauge, Registry};

/// Prometheus metrics collector
pub struct MetricsCollector {
    pub http_requests_total: Counter,
    pub http_request_duration_seconds: Histogram,
    pub active_connections: IntGauge,
    pub backend_errors: Counter,
}

impl MetricsCollector {
    pub fn new(registry: &Registry) -> Result<Self, prometheus::Error> {
        let http_requests_total = Counter::new(
            "aetheredge_http_requests_total",
            "Total HTTP requests processed",
        )?;
        registry.register(Box::new(http_requests_total.clone()))?;

        let http_request_duration_seconds = Histogram::new(
            "aetheredge_http_request_duration_seconds",
            "HTTP request duration in seconds",
        )?;
        registry.register(Box::new(http_request_duration_seconds.clone()))?;

        let active_connections =
            IntGauge::new("aetheredge_active_connections", "Number of active connections")?;
        registry.register(Box::new(active_connections.clone()))?;

        let backend_errors = Counter::new(
            "aetheredge_backend_errors_total",
            "Total backend errors",
        )?;
        registry.register(Box::new(backend_errors.clone()))?;

        Ok(Self {
            http_requests_total,
            http_request_duration_seconds,
            active_connections,
            backend_errors,
        })
    }
}
