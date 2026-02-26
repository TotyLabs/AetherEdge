use crate::errors::{ConfigError, Result};
use crate::AetherEdgeConfig;
use std::path::Path;

/// Parser for loading and validating configurations
pub struct ConfigParser;

impl ConfigParser {
    /// Load configuration from a YAML file
    pub async fn from_yaml_file<P: AsRef<Path>>(path: P) -> Result<AetherEdgeConfig> {
        let content = tokio::fs::read_to_string(&path).await?;
        Self::parse_yaml(&content)
    }

    /// Load configuration from a JSON file
    pub async fn from_json_file<P: AsRef<Path>>(path: P) -> Result<AetherEdgeConfig> {
        let content = tokio::fs::read_to_string(&path).await?;
        Self::parse_json(&content)
    }

    /// Parse YAML string
    pub fn parse_yaml(content: &str) -> Result<AetherEdgeConfig> {
        let config: AetherEdgeConfig = serde_yaml::from_str(content)?;
        Self::validate(&config)?;
        Ok(config)
    }

    /// Parse JSON string
    pub fn parse_json(content: &str) -> Result<AetherEdgeConfig> {
        let config: AetherEdgeConfig = serde_json::from_str(content)?;
        Self::validate(&config)?;
        Ok(config)
    }

    /// Validate configuration
    fn validate(config: &AetherEdgeConfig) -> Result<()> {
        // Check listeners
        if config.listeners.is_empty() {
            return Err(ConfigError::ValidationError(
                "At least one listener must be configured".to_string(),
            ));
        }

        // Check routes
        if config.routes.is_empty() {
            return Err(ConfigError::ValidationError(
                "At least one route must be configured".to_string(),
            ));
        }

        // Check clusters
        if config.clusters.is_empty() {
            return Err(ConfigError::ValidationError(
                "At least one cluster must be configured".to_string(),
            ));
        }

        // Validate route references
        let cluster_names: std::collections::HashSet<_> =
            config.clusters.iter().map(|c| &c.name).collect();

        for route in &config.routes {
            if !cluster_names.contains(&route.cluster) {
                return Err(ConfigError::ValidationError(format!(
                    "Route {} references unknown cluster {}",
                    route.name, route.cluster
                )));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_yaml() {
        let yaml = r#"
version: "1.0"
listeners:
  - name: "https"
    bind: "0.0.0.0"
    port: 443
routes:
  - name: "api"
    matchers:
      - type: "path"
        pattern: "/api/*"
    cluster: "api-cluster"
clusters:
  - name: "api-cluster"
    backends:
      - id: "api-1"
        addr: "127.0.0.1:8080"
policies: []
observability: {}
admin: {}
"#;

        let config = ConfigParser::parse_yaml(yaml);
        assert!(config.is_ok());
    }
}
