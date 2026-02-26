//! Web Application Firewall (WAF) - Basic protection rules
//!
//! Provides regex-based pattern matching for SQL injection, XSS, and other threats.

use crate::errors::{SecurityError, Result};
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    // Common SQL injection patterns
    static ref SQL_INJECTION_PATTERN: Regex = Regex::new(
        r#"(?i)(union|select|insert|update|delete|drop|create|alter|exec|execute|script|<|>|'|"|;)"#
    ).unwrap();
    
    // Common XSS patterns
    static ref XSS_PATTERN: Regex = Regex::new(
        r#"(?i)(<script|javascript:|onerror=|onload=|onclick=|<iframe|<embed|<object)"#
    ).unwrap();
    
    // Path traversal patterns
    static ref PATH_TRAVERSAL_PATTERN: Regex = Regex::new(
        r#"(\.\./|\.\.|\.\.\\|\.\.%2F|%2e%2e)"#
    ).unwrap();
}

/// WAF rule type
#[derive(Debug, Clone)]
pub enum WafRuleType {
    SqlInjection,
    XSS,
    PathTraversal,
    Custom(String),
}

/// Web Application Firewall
pub struct Waf {
    enabled: bool,
    rules: Vec<WafRuleType>,
}

impl Waf {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            rules: vec![
                WafRuleType::SqlInjection,
                WafRuleType::XSS,
                WafRuleType::PathTraversal,
            ],
        }
    }

    /// Check request against WAF rules
    pub fn check_request(&self, path: &str, query: Option<&str>) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }

        // Check path
        if self.check_pattern(path, &SQL_INJECTION_PATTERN)
            || self.check_pattern(path, &XSS_PATTERN)
            || self.check_pattern(path, &PATH_TRAVERSAL_PATTERN)
        {
            return Err(SecurityError::WafRuleViolation);
        }

        // Check query parameters
        if let Some(q) = query {
            if self.check_pattern(q, &SQL_INJECTION_PATTERN)
                || self.check_pattern(q, &XSS_PATTERN)
            {
                return Err(SecurityError::WafRuleViolation);
            }
        }

        Ok(())
    }

    fn check_pattern(&self, input: &str, pattern: &Regex) -> bool {
        pattern.is_match(input)
    }

    /// Add custom rule
    pub fn add_rule(&mut self, rule: WafRuleType) {
        self.rules.push(rule);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sql_injection_detection() {
        let waf = Waf::new(true);
        let result = waf.check_request("/api/users?id=1 OR 1=1", None);
        assert!(result.is_err());
    }

    #[test]
    fn test_xss_detection() {
        let waf = Waf::new(true);
        let result = waf.check_request("/api/search?q=<script>alert('xss')</script>", None);
        assert!(result.is_err());
    }

    #[test]
    fn test_path_traversal_detection() {
        let waf = Waf::new(true);
        let result = waf.check_request("/api/files/../../etc/passwd", None);
        assert!(result.is_err());
    }

    #[test]
    fn test_clean_request() {
        let waf = Waf::new(true);
        let result = waf.check_request("/api/users/123", None);
        assert!(result.is_ok());
    }

    #[test]
    fn test_waf_disabled() {
        let waf = Waf::new(false);
        let result = waf.check_request("/api/users?id=1 OR 1=1", None);
        assert!(result.is_ok());
    }
}
