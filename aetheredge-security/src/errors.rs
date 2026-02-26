use thiserror::Error;

#[derive(Error, Debug)]
pub enum SecurityError {
    #[error("JWT validation failed: {0}")]
    JwtValidationFailed(String),

    #[error("Invalid token")]
    InvalidToken,

    #[error("Token expired")]
    TokenExpired,

    #[error("Rate limit exceeded")]
    RateLimitExceeded,

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Forbidden")]
    Forbidden,

    #[error("mTLS validation failed: {0}")]
    MtlsValidationFailed(String),

    #[error("WAF rule violation")]
    WafRuleViolation,
}

pub type Result<T> = std::result::Result<T, SecurityError>;
