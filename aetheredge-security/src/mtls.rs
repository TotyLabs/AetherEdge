//! Mutual TLS (mTLS) support for client certificate validation

use crate::errors::{SecurityError, Result};
use std::path::Path;

/// mTLS configuration
#[derive(Debug, Clone)]
pub struct MtlsConfig {
    pub enabled: bool,
    pub ca_cert_path: String,
    pub require_client_cert: bool,
}

impl Default for MtlsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            ca_cert_path: String::new(),
            require_client_cert: false,
        }
    }
}

/// mTLS validator for client certificates
pub struct MtlsValidator {
    config: MtlsConfig,
}

impl MtlsValidator {
    pub fn new(config: MtlsConfig) -> Self {
        Self { config }
    }

    /// Validate client certificate
    pub fn validate_certificate(&self, cert_der: &[u8]) -> Result<()> {
        if !self.config.enabled {
            return Ok(());
        }

        // In production, use rustls or similar to validate certificates
        // This is a placeholder for the architecture
        if cert_der.is_empty() && self.config.require_client_cert {
            return Err(SecurityError::MtlsValidationFailed(
                "Client certificate required but not provided".to_string(),
            ));
        }

        Ok(())
    }

    /// Check if CA certificate exists
    pub fn verify_ca_cert_exists(&self) -> Result<()> {
        if !self.config.enabled {
            return Ok(());
        }

        let path = Path::new(&self.config.ca_cert_path);
        if !path.exists() {
            return Err(SecurityError::MtlsValidationFailed(
                format!("CA certificate not found at {}", self.config.ca_cert_path),
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mtls_disabled() {
        let config = MtlsConfig::default();
        let validator = MtlsValidator::new(config);
        assert!(validator.validate_certificate(&[]).is_ok());
    }

    #[test]
    fn test_mtls_certificate_required() {
        let mut config = MtlsConfig::default();
        config.enabled = true;
        config.require_client_cert = true;

        let validator = MtlsValidator::new(config);
        assert!(validator.validate_certificate(&[]).is_err());
    }
}
