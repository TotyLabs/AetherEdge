# Testing AetherEdge

This guide explains how to test AetherEdge proxy in different scenarios.

## Prerequisites

- Rust 1.70+
- `cargo`
- `curl` for making HTTP requests
- Optional: `wrk` for load testing

## Running Examples

### 1. Simple Proxy Example

**Terminal 1 - Start echo servers:**
\`\`\`bash
cargo run --example echo_server -- 3001
\`\`\`

**Terminal 2 - Start another echo server:**
\`\`\`bash
cargo run --example echo_server -- 3002
\`\`\`

**Terminal 3 - Start the proxy:**
\`\`\`bash
cargo run --example simple_proxy
\`\`\`

**Terminal 4 - Make requests:**
\`\`\`bash
# Single request
curl -v http://localhost:8080/api/users

# Test round-robin load balancing (multiple requests)
for i in {1..10}; do curl http://localhost:8080/api/users | jq '.from'; done
\`\`\`

Expected output: Requests alternate between the two backend servers.

### 2. Advanced Routing Example

\`\`\`bash
cargo run --example advanced_routing
\`\`\`

Test different routes:
\`\`\`bash
# Should go to api-cluster
curl http://localhost:8080/api/users

# Only GET/POST allowed
curl -X DELETE http://localhost:8080/api/users  # Should fail

# Static route
curl http://localhost:8080/static/style.css
\`\`\`

## Load Testing

### Using `wrk`

Install wrk:
\`\`\`bash
# macOS
brew install wrk

# Ubuntu
sudo apt-get install wrk
\`\`\`

Run load test:
\`\`\`bash
# 4 threads, 100 concurrent connections, 30 second test
wrk -t4 -c100 -d30s http://localhost:8080/api/users

# Custom request rate
wrk -t4 -c100 -d30s -R1000 http://localhost:8080/api/users
\`\`\`

### Using Apache Bench

\`\`\`bash
# 10000 requests, 100 concurrent
ab -n 10000 -c 100 http://localhost:8080/api/users

# With specific headers
ab -H "X-Custom: value" -n 10000 -c 100 http://localhost:8080/api/users
\`\`\`

### Using `cargo-load`

\`\`\`bash
# Install
cargo install cargo-load

# Run test
cargo load http://localhost:8080/api/users --threads 4 --connections 100 --duration 30s
\`\`\`

## Performance Benchmarking

Enable detailed logging:
\`\`\`bash
RUST_LOG=aetheredge=debug cargo run --example simple_proxy
\`\`\`

Look for timing information in logs:
\`\`\`
"Request completed: GET /api/users -> 200 in 2ms (backend: 1ms, route: api-route, backend: api-1)"
\`\`\`

### Latency Percentiles

Create a load test script:
\`\`\`bash
#!/bin/bash

# Run wrk and parse results
wrk -t4 -c100 -d30s http://localhost:8080/api/users | grep -E "Latency|Requests/sec"
\`\`\`

## Unit Tests

Run all unit tests:
\`\`\`bash
cargo test --all
\`\`\`

Run tests for specific crate:
\`\`\`bash
cargo test --package aetheredge-core
\`\`\`

Run with output:
\`\`\`bash
cargo test --all -- --nocapture
\`\`\`

## Integration Tests

Create custom integration tests:

```rust
#[tokio::test]
async fn test_proxy_forwards_request() {
    // Setup proxy and backends
    // Make request
    // Assert response
}
