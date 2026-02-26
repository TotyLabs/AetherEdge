#!/bin/bash

set -e

YELLOW='\033[1;33m'
GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m'

echo -e "${YELLOW}🚀 AetherEdge Quick Test${NC}"
echo "=========================="
echo ""

echo -e "${YELLOW}📋 Testing AetherEdge Examples...${NC}"
echo ""

# Check if examples are built
if [ ! -f ./target/release/examples/simple_proxy ]; then
    echo -e "${RED}❌ Examples not built. Run: cargo build --release --examples${NC}"
    exit 1
fi

echo -e "${GREEN}✅ Examples found${NC}"
echo ""

echo -e "${YELLOW}🧪 Quick Test Instructions:${NC}"
echo ""
echo "Terminal 1 - Start echo servers:"
echo "  cargo run --example echo_server -- 3001"
echo "  cargo run --example echo_server -- 3002"
echo ""
echo "Terminal 2 - Start proxy:"
echo "  cargo run --example simple_proxy"
echo ""
echo "Terminal 3 - Test proxy:"
echo "  curl http://localhost:8080/api/users"
echo "  curl http://localhost:8080/api/test"
echo ""
echo -e "${YELLOW}🧪 Load Balancing Test:${NC}"
echo "  for i in {1..10}; do curl -s http://localhost:8080/api/users | jq '.from'; done"
echo ""
echo -e "${YELLOW}📊 Debugging:${NC}"
echo "  RUST_LOG=aetheredge=debug cargo run --example simple_proxy"
echo ""
echo -e "${GREEN}✓ Ready to test!${NC}"
