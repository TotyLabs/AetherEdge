use crate::types::*;
use crate::errors::{AetherEdgeError, Result};
use parking_lot::RwLock;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tracing::{info, warn, error};
use hyper::Client;

/// Load balancer for backend selection with health checking
pub struct LoadBalancer {
    cluster: Arc<RwLock<Cluster>>,
    round_robin_counter: Arc<AtomicUsize>,
    backend_last_check: Arc<RwLock<std::collections::HashMap<String, Instant>>>,
}

impl LoadBalancer {
    pub fn new(cluster: Cluster) -> Self {
        Self {
            cluster: Arc::new(RwLock::new(cluster)),
            round_robin_counter: Arc::new(AtomicUsize::new(0)),
            backend_last_check: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }

    /// Start background health check task
    pub fn start_health_checks(self: Arc<Self>) {
        tokio::spawn(async move {
            loop {
                self.perform_health_checks().await;
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        });
    }

    async fn perform_health_checks(&self) {
        let cluster = self.cluster.read();
        let client = Client::new();

        for backend in &cluster.backends {
            if backend.status == BackendStatus::Draining {
                continue;
            }

            let health_url = format!(
                "http://{}{}",
                backend.addr,
                cluster.health_check_path
            );

            let timeout = Duration::from_secs(cluster.health_check_timeout_secs);

            match tokio::time::timeout(timeout, client.get(health_url.parse().unwrap())).await {
                Ok(Ok(response)) => {
                    if response.status().is_success() {
                        if backend.status != BackendStatus::Healthy {
                            info!("Backend {} is now healthy", backend.id);
                            let mut cluster_mut = self.cluster.write();
                            if let Some(b) = cluster_mut.backends.iter_mut().find(|b| b.id == backend.id) {
                                b.status = BackendStatus::Healthy;
                            }
                        }
                    } else {
                        warn!("Backend {} returned status {}", backend.id, response.status());
                        let mut cluster_mut = self.cluster.write();
                        if let Some(b) = cluster_mut.backends.iter_mut().find(|b| b.id == backend.id) {
                            b.status = BackendStatus::Unhealthy;
                        }
                    }
                }
                Ok(Err(e)) => {
                    error!("Health check failed for {}: {}", backend.id, e);
                    let mut cluster_mut = self.cluster.write();
                    if let Some(b) = cluster_mut.backends.iter_mut().find(|b| b.id == backend.id) {
                        b.status = BackendStatus::Unhealthy;
                    }
                }
                Err(_) => {
                    error!("Health check timeout for {}", backend.id);
                    let mut cluster_mut = self.cluster.write();
                    if let Some(b) = cluster_mut.backends.iter_mut().find(|b| b.id == backend.id) {
                        b.status = BackendStatus::Unhealthy;
                    }
                }
            }
        }
    }

    /// Select a healthy backend based on the configured strategy
    pub fn select_backend(&self, request: &HttpRequest) -> Result<Backend> {
        let cluster = self.cluster.read();

        let healthy_backends: Vec<_> = cluster
            .backends
            .iter()
            .filter(|b| b.status == BackendStatus::Healthy)
            .collect();

        if healthy_backends.is_empty() {
            return Err(AetherEdgeError::BackendError(
                "No healthy backends available".to_string(),
            ));
        }

        let selected = match cluster.lb_strategy {
            LoadBalancingStrategy::RoundRobin => {
                self.select_round_robin(&healthy_backends)
            }
            LoadBalancingStrategy::LeastConnections => {
                self.select_least_connections(&healthy_backends)
            }
            LoadBalancingStrategy::Random => {
                self.select_random(&healthy_backends)
            }
            LoadBalancingStrategy::Weighted => {
                self.select_weighted(&healthy_backends)
            }
            LoadBalancingStrategy::IpHash => {
                self.select_ip_hash(&healthy_backends, &request.remote_addr)
            }
        };

        Ok(selected.clone())
    }

    fn select_round_robin(&self, backends: &[&Backend]) -> &Backend {
        let idx = self.round_robin_counter.fetch_add(1, Ordering::Relaxed) % backends.len();
        backends[idx]
    }

    fn select_least_connections(&self, backends: &[&Backend]) -> &Backend {
        backends
            .iter()
            .min_by_key(|b| b.active_connections)
            .unwrap()
    }

    fn select_random(&self, backends: &[&Backend]) -> &Backend {
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};

        let mut hasher = RandomState::new().build_hasher();
        hasher.write_usize(self.round_robin_counter.load(Ordering::Relaxed));
        let idx = (hasher.finish() as usize) % backends.len();
        backends[idx]
    }

    fn select_weighted(&self, backends: &[&Backend]) -> &Backend {
        let total_weight: u32 = backends.iter().map(|b| b.weight).sum();
        let mut rng_value =
            (self.round_robin_counter.fetch_add(1, Ordering::Relaxed) as u32) % total_weight;

        for backend in backends {
            if rng_value < backend.weight {
                return backend;
            }
            rng_value -= backend.weight;
        }

        backends[0]
    }

    fn select_ip_hash(&self, backends: &[&Backend], addr: &std::net::SocketAddr) -> &Backend {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        addr.hash(&mut hasher);
        let idx = (hasher.finish() as usize) % backends.len();
        backends[idx]
    }
}
