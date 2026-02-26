use crate::errors::{SecurityError, Result};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: u64,
    pub iat: u64,
    pub iss: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// JWT token validator
pub struct JwtValidator {
    issuer: String,
    algorithm: Algorithm,
    decoding_key: DecodingKey,
}

impl JwtValidator {
    pub fn new(issuer: String, public_key: &str) -> Result<Self> {
        let decoding_key = DecodingKey::from_rsa_pem(public_key.as_bytes())
            .map_err(|e| SecurityError::JwtValidationFailed(format!("Invalid key: {}", e)))?;

        Ok(Self {
            issuer,
            algorithm: Algorithm::RS256,
            decoding_key,
        })
    }

    pub fn validate(&self, token: &str) -> Result<Claims> {
        let validation = Validation::new(self.algorithm);

        let data = decode::<Claims>(token, &self.decoding_key, &validation)
            .map_err(|e| SecurityError::JwtValidationFailed(e.to_string()))?;

        // Verify issuer if present
        if let Some(iss) = &data.claims.iss {
            if iss != &self.issuer {
                return Err(SecurityError::JwtValidationFailed(
                    "Invalid issuer".to_string(),
                ));
            }
        }

        Ok(data.claims)
    }

    pub fn extract_from_header(auth_header: &str) -> Result<String> {
        if !auth_header.starts_with("Bearer ") {
            return Err(SecurityError::InvalidToken);
        }

        Ok(auth_header[7..].to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_bearer_token() {
        let header = "Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...";
        let token = JwtValidator::extract_from_header(header);
        assert!(token.is_ok());
        assert_eq!(token.unwrap(), "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...");
    }

    #[test]
    fn test_invalid_bearer_token() {
        let header = "Basic dXNlcjpwYXNz";
        let token = JwtValidator::extract_from_header(header);
        assert!(token.is_err());
    }
}
