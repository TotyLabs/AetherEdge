//! AetherEdge Security Module
//!
//! Provides JWT validation, rate limiting, mTLS support, and other security features.

pub mod jwt;
pub mod rate_limit;
pub mod errors;
pub mod waf;
pub mod mtls;

pub use jwt::JwtValidator;
pub use rate_limit::RateLimiter;
pub use errors::{SecurityError, Result};
pub use waf::Waf;
pub use mtls::{MtlsValidator, MtlsConfig};
use async_trait::async_trait;
use aetheredge_core::HttpRequest;

/// Trait for security policies
#[async_trait]
pub trait SecurityPolicy: Send + Sync {
    async fn apply(&self, request: &HttpRequest) -> Result<()>;
}
