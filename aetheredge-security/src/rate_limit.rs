use crate::errors::{SecurityError, Result};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct RateLimitConfig {
    pub requests_per_second: u32,
    pub burst_size: u32,
}

/// Rate limiter using token bucket algorithm
pub struct RateLimiter {
    config: RateLimitConfig,
    buckets: Arc<RwLock<HashMap<String, TokenBucket>>>,
    cleanup_interval: Duration,
}

struct TokenBucket {
    tokens: f64,
    last_refill: Instant,
}

impl RateLimiter {
    pub fn new(config: RateLimitConfig) -> Self {
        Self {
            config,
            buckets: Arc::new(RwLock::new(HashMap::new())),
            cleanup_interval: Duration::from_secs(60),
        }
    }

    /// Check if request from given IP is allowed
    pub fn check(&self, ip: &IpAddr) -> Result<()> {
        let key = ip.to_string();
        let mut buckets = self.buckets.write();

        let bucket = buckets.entry(key).or_insert_with(|| TokenBucket {
            tokens: self.config.burst_size as f64,
            last_refill: Instant::now(),
        });

        // Refill tokens based on time elapsed
        let elapsed = bucket.last_refill.elapsed().as_secs_f64();
        bucket.tokens = (bucket.tokens
            + (elapsed * self.config.requests_per_second as f64))
            .min(self.config.burst_size as f64);
        bucket.last_refill = Instant::now();

        // Check if we have tokens
        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            Ok(())
        } else {
            Err(SecurityError::RateLimitExceeded)
        }
    }

    /// Check rate limit per user (from JWT subject)
    pub fn check_per_user(&self, user_id: &str) -> Result<()> {
        let key = format!("user:{}", user_id);
        let mut buckets = self.buckets.write();

        let bucket = buckets.entry(key).or_insert_with(|| TokenBucket {
            tokens: self.config.burst_size as f64,
            last_refill: Instant::now(),
        });

        let elapsed = bucket.last_refill.elapsed().as_secs_f64();
        bucket.tokens = (bucket.tokens
            + (elapsed * self.config.requests_per_second as f64))
            .min(self.config.burst_size as f64);
        bucket.last_refill = Instant::now();

        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            Ok(())
        } else {
            Err(SecurityError::RateLimitExceeded)
        }
    }

    /// Manual cleanup of old buckets
    pub fn cleanup(&self) {
        let mut buckets = self.buckets.write();
        let now = Instant::now();

        buckets.retain(|_, bucket| now.duration_since(bucket.last_refill) < Duration::from_secs(300));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limiting() {
        let config = RateLimitConfig {
            requests_per_second: 10,
            burst_size: 10,
        };
        let limiter = RateLimiter::new(config);
        let ip: IpAddr = "192.168.1.1".parse().unwrap();

        // Should allow first 10 requests (burst size)
        for _ in 0..10 {
            assert!(limiter.check(&ip).is_ok());
        }

        // Should reject 11th request
        assert!(limiter.check(&ip).is_err());
    }
}
