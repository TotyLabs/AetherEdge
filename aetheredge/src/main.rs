//! AetherEdge Reverse Proxy
//!
//! High-performance, Rust-based reverse proxy with WASM extensibility.

use aetheredge_config::ConfigParser;
use aetheredge_core::{Listener, ListenerConfig, Router, LoadBalancer, Cluster, Route, Matcher, PathMatchType, HttpMethod, LoadBalancingStrategy, Backend, BackendStatus};
use aetheredge_observability::setup_logging;
use aetheredge_admin::AdminServer;
use std::net::SocketAddr;
use std::sync::Arc;
use std::collections::HashMap;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    setup_logging();

    info!("Starting AetherEdge Reverse Proxy v{}", env!("CARGO_PKG_VERSION"));

    // Load configuration
    let config_path = std::env::var("AETHEREDGE_CONFIG")
        .unwrap_or_else(|_| "config.yaml".to_string());

    let config = ConfigParser::from_yaml_file(&config_path).await?;
    info!("Configuration loaded from: {}", config_path);

    // Create router
    let router = Arc::new(Router::new());

    // Convert config routes to internal routes
    for route_cfg in &config.routes {
        let matchers = route_cfg
            .matchers
            .iter()
            .map(|m| match m {
                aetheredge_config::MatcherConfig::Host { pattern } => {
                    Matcher::Host {
                        pattern: pattern.clone(),
                    }
                }
                aetheredge_config::MatcherConfig::Path {
                    pattern,
                    match_type,
                } => {
                    let mt = match match_type.as_deref() {
                        Some("prefix") => PathMatchType::Prefix,
                        Some("regex") => PathMatchType::Regex,
                        _ => PathMatchType::Exact,
                    };
                    Matcher::Path {
                        pattern: pattern.clone(),
                        match_type: mt,
                    }
                }
                aetheredge_config::MatcherConfig::Method { methods } => {
                    let methods: Vec<_> = methods
                        .iter()
                        .filter_map(|m| match m.to_uppercase().as_str() {
                            "GET" => Some(HttpMethod::Get),
                            "POST" => Some(HttpMethod::Post),
                            "PUT" => Some(HttpMethod::Put),
                            "DELETE" => Some(HttpMethod::Delete),
                            "PATCH" => Some(HttpMethod::Patch),
                            _ => None,
                        })
                        .collect();
                    Matcher::Method { methods }
                }
                aetheredge_config::MatcherConfig::Header { key, pattern } => {
                    Matcher::Header {
                        key: key.clone(),
                        pattern: pattern.clone(),
                    }
                }
                aetheredge_config::MatcherConfig::Query { key, pattern } => {
                    Matcher::Query {
                        key: key.clone(),
                        pattern: pattern.clone(),
                    }
                }
            })
            .collect();

        let route = Route {
            name: route_cfg.name.clone(),
            matchers,
            cluster: route_cfg.cluster.clone(),
            policies: route_cfg.policies.clone().unwrap_or_default(),
            transformations: route_cfg.transformations.clone().unwrap_or_default(),
            priority: route_cfg.priority.unwrap_or(100),
        };

        router.add_route(route)?;
    }

    info!("Routes configured: {}", config.routes.len());

    // Create load balancers for each cluster
    let mut load_balancers: HashMap<String, Arc<LoadBalancer>> = HashMap::new();

    for cluster_cfg in &config.clusters {
        let backends = cluster_cfg
            .backends
            .iter()
            .map(|b| {
                let addr: SocketAddr = b.addr.parse().expect("Invalid backend address");
                Backend {
                    id: b.id.clone(),
                    addr,
                    weight: b.weight.unwrap_or(1),
                    status: BackendStatus::Healthy,
                    active_connections: 0,
                    total_requests: 0,
                    total_errors: 0,
                }
            })
            .collect();

        let lb_strategy = match cluster_cfg.load_balancing.as_deref() {
            Some("least_connections") => LoadBalancingStrategy::LeastConnections,
            Some("random") => LoadBalancingStrategy::Random,
            Some("weighted") => LoadBalancingStrategy::Weighted,
            Some("ip_hash") => LoadBalancingStrategy::IpHash,
            _ => LoadBalancingStrategy::RoundRobin,
        };

        let cluster = Cluster {
            name: cluster_cfg.name.clone(),
            backends,
            lb_strategy,
            health_check_interval_secs: 10,
            health_check_timeout_secs: 5,
            health_check_path: "/health".to_string(),
        };

        let lb = Arc::new(LoadBalancer::new(cluster));
        load_balancers.insert(cluster_cfg.name.clone(), lb);
    }

    info!("Clusters configured: {}", config.clusters.len());

    let load_balancers = Arc::new(load_balancers);

    // Start HTTP listeners
    for listener_cfg in &config.listeners {
        let listener_config = ListenerConfig {
            name: listener_cfg.name.clone(),
            bind_addr: listener_cfg.bind.clone(),
            bind_port: listener_cfg.port,
            use_tls: listener_cfg.tls.is_some(),
            tls_cert_path: listener_cfg
                .tls
                .as_ref()
                .map(|t| t.cert_file.clone()),
            tls_key_path: listener_cfg.tls.as_ref().map(|t| t.key_file.clone()),
        };

        let listener = Listener::new(listener_config);
        let router_clone = Arc::clone(&router);
        let lb_clone = Arc::clone(&load_balancers);

        tokio::spawn(async move {
            if let Err(e) = listener.start(router_clone, lb_clone).await {
                eprintln!("Listener error: {}", e);
            }
        });
    }

    // Start Admin API
    let admin_config = &config.admin;
    let admin_bind = admin_config
        .bind
        .clone()
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let admin_port = admin_config.port.unwrap_or(9001);

    let admin_server = AdminServer::new(admin_bind, admin_port);

    tokio::spawn(async move {
        if let Err(e) = admin_server.start().await {
            eprintln!("Admin server error: {}", e);
        }
    });

    info!("AetherEdge is running. Press Ctrl+C to stop.");

    // Wait indefinitely
    tokio::signal::ctrl_c().await?;
    info!("Shutting down AetherEdge...");

    Ok(())
}
