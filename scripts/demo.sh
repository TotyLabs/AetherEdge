#!/bin/bash

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${YELLOW}🚀 AetherEdge Demo Setup${NC}"
echo ""

if ! command -v cargo &> /dev/null; then
    echo -e "${RED}❌ cargo not found. Please install Rust.${NC}"
    exit 1
fi

echo -e "${YELLOW}Building AetherEdge...${NC}"
cargo build --release --examples 2>&1 | grep -E "(Compiling|Finished)" || true

echo ""
echo -e "${GREEN}✅ Build complete!${NC}"
echo ""
echo -e "${YELLOW}Starting demo services...${NC}"
echo ""

# Function to cleanup on exit
cleanup() {
    echo ""
    echo -e "${YELLOW}Cleaning up...${NC}"
    pkill -f "simple_proxy\|echo_server" || true
    exit 0
}

trap cleanup EXIT INT TERM

echo -e "${GREEN}[1/3]${NC} Starting echo server on port 3001..."
./target/release/examples/echo_server 3001 > /tmp/echo1.log 2>&1 &
ECHO1_PID=$!

echo -e "${GREEN}[2/3]${NC} Starting echo server on port 3002..."
./target/release/examples/echo_server 3002 > /tmp/echo2.log 2>&1 &
ECHO2_PID=$!

sleep 1

# Start proxy
echo -e "${GREEN}[3/3]${NC} Starting AetherEdge proxy on port 8080..."
RUST_LOG=aetheredge=info ./target/release/examples/simple_proxy > /tmp/proxy.log 2>&1 &
PROXY_PID=$!

sleep 2

echo ""
echo -e "${GREEN}✅ All services running!${NC}"
echo ""
echo -e "${YELLOW}📍 Service Status:${NC}"
echo "   Echo Server 1 (3001): PID=$ECHO1_PID"
echo "   Echo Server 2 (3002): PID=$ECHO2_PID"
echo "   AetherEdge Proxy (8080): PID=$PROXY_PID"
echo ""
echo -e "${YELLOW}🧪 Test Commands:${NC}"
echo "   # Single request"
echo "   curl http://localhost:8080/api/users"
echo ""
echo "   # Test load balancing (should alternate between servers)"
echo "   for i in {1..5}; do curl -s http://localhost:8080/api/users | jq '.from'; done"
echo ""
echo "   # View logs"
echo "   tail -f /tmp/proxy.log"
echo ""
echo -e "${YELLOW}Press Ctrl+C to stop all services${NC}"
echo ""

# Keep running
wait
