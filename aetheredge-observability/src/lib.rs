//! AetherEdge Observability Module
//!
//! Provides metrics, logging, and tracing capabilities.

pub mod metrics;
pub mod logging;

pub use metrics::MetricsCollector;
pub use logging::setup_logging;
