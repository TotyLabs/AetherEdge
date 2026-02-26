use thiserror::Error;

#[derive(Error, Debug)]
pub enum AetherEdgeError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Routing error: {0}")]
    RoutingError(String),

    #[error("Backend error: {0}")]
    BackendError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Security error: {0}")]
    SecurityError(String),

    #[error("WASM error: {0}")]
    WasmError(String),

    #[error("Invalid request: {0}")]
    InvalidRequest(String),

    #[error("Timeout")]
    Timeout,

    #[error("Circuit breaker open")]
    CircuitBreakerOpen,

    #[error("Rate limit exceeded")]
    RateLimitExceeded,

    #[error("Forwarding error: {0}")]
    ForwardingError(String),

    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("HTTP error: {0}")]
    HttpError(#[from] hyper::Error),

    #[error("Invalid URI: {0}")]
    InvalidUri(#[from] hyper::http::uri::InvalidUri),
}

pub type Result<T> = std::result::Result<T, AetherEdgeError>;
