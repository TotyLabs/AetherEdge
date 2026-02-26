# AetherEdge - Getting Started Guide (Phases 1-4)

## Prerequisites

- Rust 1.70+ ([Install](https://rustup.rs/))
- Cargo
- `curl` for testing
- Optional: `wrk` for load testing

## Quick Start (2 minutes)

### Terminal 1: Start first echo server
\`\`\`bash
cargo run --example echo_server -- 3001
\`\`\`

### Terminal 2: Start second echo server
\`\`\`bash
cargo run --example echo_server -- 3002
\`\`\`

### Terminal 3: Start AetherEdge proxy
\`\`\`bash
cargo run --example simple_proxy
\`\`\`

### Terminal 4: Test the proxy
\`\`\`bash
curl http://localhost:8080/api/users
\`\`\`

Expected JSON response with trace ID, path, and which backend served the request.

## What's Working (Phases 1-4)

### Phase 1: Workspace Setup ✅
- 8 modular Rust crates
- Complete error handling
- Type system foundation

### Phase 2: HTTP Listener ✅
- TCP listener on 127.0.0.1:8080
- Full HTTP/1.1 request parsing
- Request body collection
- Trace ID generation (UUID per request)
- Structured logging

### Phase 3: Router & Load Balancer ✅

**Router Features:**
- Host matching (example.com, *.example.com)
- Path matching (prefix, exact, regex, parameters)
- Method filtering (GET, POST, PUT, etc)
- Header matching
- Query parameter matching
- Priority-based route selection

**Load Balancer Features:**
- Round Robin (even distribution)
- Least Connections (fewest active)
- Random selection
- Weighted distribution
- IP Hash (consistent per client)
- Active health checks (HTTP GET every 5 seconds)
- Passive failure detection

### Phase 4: Request/Response Forwarding ✅
- Full HTTP/1.1 forwarding to backends
- Request body forwarding (POST, PUT, PATCH)
- Header copying (with hop-by-hop filtering)
- X-Forwarded-* header injection
- Trace ID propagation
- Response streaming
- Latency measurement

## Project Structure

\`\`\`
aetheredge/
├── aetheredge-core/src/
│   ├── listener.rs        ← HTTP listener + forwarding (Phase 2-4)
│   ├── router.rs          ← Advanced routing (Phase 3)
│   ├── loadbalancer.rs    ← LB + health checks (Phase 3)
│   ├── forwarder.rs       ← Backend forwarding (Phase 4)
│   ├── types.rs           ← Core types
│   ├── errors.rs          ← Error handling
│   └── lib.rs             ← Module exports
│
├── aetheredge-config/     ← Configuration system
├── aetheredge-security/   ← Security policies (JWT, rate limit)
├── aetheredge-wasm/       ← WASM runtime
├── aetheredge-observability/ ← Metrics & logging
├── aetheredge-admin/      ← Admin REST API
├── aetheredge/            ← Main binary
│
├── examples/
│   ├── simple_proxy.rs    ← Working proxy with 2 backends
│   ├── echo_server.rs     ← Test server for backends
│   └── advanced_routing.rs ← Complex routing example
│
├── scripts/
│   ├── build.sh           ← Build everything
│   ├── test.sh            ← Run tests
│   ├── demo.sh            ← Automated demo
│   ├── load-test.sh       ← Performance testing
│   └── quick-test.sh      ← Quick verification
│
└── docs/
    ├── TESTING.md         ← Testing guide
    ├── ARCHITECTURE.md    ← Full architecture
    └── PHASE_4_SUMMARY.md ← Phase 4 details
\`\`\`

## Building

### Build everything
\`\`\`bash
cargo build --release --all
cargo build --release --examples
\`\`\`

### Build in debug mode (faster compilation)
\`\`\`bash
cargo build --all
\`\`\`

### Run tests
\`\`\`bash
cargo test --all
\`\`\`

## Testing Load Balancing

Round-robin should alternate between servers:

\`\`\`bash
# Run 10 requests and show which backend handled each
for i in {1..10}; do 
  echo "Request $i:"
  curl -s http://localhost:8080/api/users | jq '.from'
done
\`\`\`

Expected output alternates between:
- 127.0.0.1:3001
- 127.0.0.1:3002

## Advanced Routing Example

\`\`\`bash
# Terminal 1: Start proxy with advanced routing
cargo run --example advanced_routing

# Terminal 2: Test different routes
curl http://localhost:8080/api/users       # → api-cluster
curl -X DELETE http://localhost:8080/api/users  # → Rejected (GET/POST only)
curl http://localhost:8080/static/style.css    # → static-cluster
curl http://localhost:8080/health          # → local-health
\`\`\`

## Automated Demo

\`\`\`bash
# Starts everything and shows test commands
bash scripts/demo.sh
\`\`\`

This will:
1. Start 2 echo servers (ports 3001, 3002)
2. Start AetherEdge proxy (port 8080)
3. Show test commands
4. Keep running for manual testing
5. Cleanup on Ctrl+C

## Performance Testing

\`\`\`bash
# Light load (1 thread, 10 conn, 10s)
bash scripts/load-test.sh lite

# Medium load (4 threads, 100 conn, 30s)
bash scripts/load-test.sh medium

# Heavy load (8 threads, 500 conn, 60s)
bash scripts/load-test.sh heavy
\`\`\`

## Debugging

### View detailed logs
\`\`\`bash
RUST_LOG=aetheredge=debug cargo run --example simple_proxy
\`\`\`

### View trace-level logs
\`\`\`bash
RUST_LOG=aetheredge=trace cargo run --example simple_proxy
\`\`\`

### Check binary size
\`\`\`bash
du -h target/release/examples/simple_proxy
# Typically 15-20 MB
\`\`\`

### Test specific request
\`\`\`bash
# POST request
curl -X POST -H "Content-Type: application/json" \
  -d '{"name":"test"}' \
  http://localhost:8080/api/users

# With verbose output
curl -v http://localhost:8080/api/users

# See response headers
curl -i http://localhost:8080/api/users
\`\`\`

## Common Commands

\`\`\`bash
# Build all
cargo build --release --all

# Run all tests
cargo test --all

# Run specific example
cargo run --example simple_proxy

# With logging enabled
RUST_LOG=aetheredge=info cargo run --example simple_proxy

# Run echo server on custom port
cargo run --example echo_server -- 9999

# Format code
cargo fmt

# Check code
cargo clippy
\`\`\`

## Configuration (config.yaml)

Basic configuration structure:

\`\`\`yaml
version: "1.0"

listeners:
  - name: "http"
    bind_addr: "127.0.0.1"
    bind_port: 8080
    use_tls: false

routes:
  - name: "api-route"
    priority: 100
    matchers:
      - type: path
        pattern: "/api/*"
        match_type: prefix
      - type: method
        methods: [GET, POST]
    cluster: "api-cluster"

clusters:
  - name: "api-cluster"
    backends:
      - id: "api-1"
        addr: "127.0.0.1:3001"
        weight: 50
      - id: "api-2"
        addr: "127.0.0.1:3002"
        weight: 50
    load_balancing: "round_robin"
    health_check_interval_secs: 10
    health_check_timeout_secs: 5
    health_check_path: "/health"
\`\`\`

## Performance Targets

| Metric | Target | Status |
|--------|--------|--------|
| Single node throughput | 100k-1M req/s | Ready to test |
| p50 latency | < 5ms | Ready to test |
| p95 latency | < 15ms | Ready to test |
| p99 latency | < 50ms | Ready to test |
| Memory (10k conn) | < 200MB | Ready to test |
| Forwarding overhead | < 2% | Ready to test |

## Troubleshooting

### "Address already in use"
\`\`\`bash
# Kill previous process
pkill -f "simple_proxy\|echo_server"
\`\`\`

### "No healthy backends"
- Verify echo servers are running on ports 3001 and 3002
- Check health check logs: `RUST_LOG=aetheredge=debug`

### High latency
- Reduce concurrent connections
- Check CPU usage with `top`
- Enable debug logging for details

### Memory usage high
- Check for connection leaks
- Monitor with `watch -n 1 'ps aux | grep simple_proxy'`

## Next Steps

After Phase 4, explore:

1. **Testing**: See `TESTING.md` for comprehensive test procedures
2. **Architecture**: See `ARCHITECTURE.md` for detailed design
3. **Phase 4 Details**: See `PHASE_4_SUMMARY.md`
4. **Development**: See `NEXT_STEPS.md` for Phases 5-12 roadmap

## Documentation Files

- `README.md` - Project overview
- `GETTING_STARTED.md` - This file
- `TESTING.md` - Testing procedures
- `ARCHITECTURE.md` - Complete architecture
- `PHASE_4_SUMMARY.md` - Phase 4 implementation details
- `NEXT_STEPS.md` - Future development roadmap

## License

MIT
