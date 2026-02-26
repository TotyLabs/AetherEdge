//! AetherEdge Configuration System
//!
//! Handles loading, parsing, validating, and hot-reloading of configurations.

pub mod parser;
pub mod watcher;
pub mod errors;

pub use parser::ConfigParser;
pub use watcher::ConfigWatcher;
pub use errors::{ConfigError, Result};
use serde::{Deserialize, Serialize};

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AetherEdgeConfig {
    pub version: String,
    pub listeners: Vec<ListenerConfig>,
    pub routes: Vec<RouteConfig>,
    pub clusters: Vec<ClusterConfig>,
    pub policies: Vec<PolicyConfig>,
    pub observability: ObservabilityConfig,
    pub admin: AdminConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListenerConfig {
    pub name: String,
    pub bind: String,
    pub port: u16,
    pub tls: Option<TlsConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TlsConfig {
    pub cert_file: String,
    pub key_file: String,
    pub min_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteConfig {
    pub name: String,
    pub priority: Option<u32>,
    pub matchers: Vec<MatcherConfig>,
    pub cluster: String,
    pub policies: Option<Vec<String>>,
    pub transformations: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum MatcherConfig {
    #[serde(rename = "host")]
    Host { pattern: String },
    #[serde(rename = "path")]
    Path { pattern: String, match_type: Option<String> },
    #[serde(rename = "method")]
    Method { methods: Vec<String> },
    #[serde(rename = "header")]
    Header { key: String, pattern: String },
    #[serde(rename = "query")]
    Query { key: String, pattern: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterConfig {
    pub name: String,
    pub backends: Vec<BackendConfig>,
    pub load_balancing: Option<String>,
    pub health_check: Option<HealthCheckConfig>,
    pub circuit_breaker: Option<CircuitBreakerConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendConfig {
    pub id: String,
    pub addr: String,
    pub weight: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckConfig {
    pub path: String,
    pub interval: Option<String>,
    pub timeout: Option<String>,
    pub healthy_threshold: Option<u32>,
    pub unhealthy_threshold: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CircuitBreakerConfig {
    pub failure_threshold: Option<u32>,
    pub recovery_timeout: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyConfig {
    pub name: String,
    pub policy_type: String,
    pub config: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservabilityConfig {
    pub metrics_enabled: Option<bool>,
    pub metrics_port: Option<u16>,
    pub logging_level: Option<String>,
    pub tracing_enabled: Option<bool>,
    pub tracing_endpoint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminConfig {
    pub bind: Option<String>,
    pub port: Option<u16>,
    pub auth_enabled: Option<bool>,
}

impl Default for AetherEdgeConfig {
    fn default() -> Self {
        Self {
            version: "1.0".to_string(),
            listeners: vec![],
            routes: vec![],
            clusters: vec![],
            policies: vec![],
            observability: ObservabilityConfig {
                metrics_enabled: Some(true),
                metrics_port: Some(9090),
                logging_level: Some("info".to_string()),
                tracing_enabled: Some(true),
                tracing_endpoint: None,
            },
            admin: AdminConfig {
                bind: Some("127.0.0.1".to_string()),
                port: Some(9001),
                auth_enabled: Some(false),
            },
        }
    }
}
