#!/bin/bash

set -e

YELLOW='\033[1;33m'
GREEN='\033[0;32m'
NC='\033[0m'

echo -e "${YELLOW}🔥 AetherEdge Load Testing${NC}"
echo ""

if [ -z "$1" ]; then
    echo "Usage: $0 [lite|medium|heavy]"
    echo ""
    echo "Profiles:"
    echo "  lite:    1 thread, 10 connections, 10s"
    echo "  medium:  4 threads, 100 connections, 30s"
    echo "  heavy:   8 threads, 500 connections, 60s"
    exit 1
fi

PROFILE=$1

case $PROFILE in
    lite)
        THREADS=1
        CONNECTIONS=10
        DURATION=10s
        ;;
    medium)
        THREADS=4
        CONNECTIONS=100
        DURATION=30s
        ;;
    heavy)
        THREADS=8
        CONNECTIONS=500
        DURATION=60s
        ;;
    *)
        echo "Unknown profile: $PROFILE"
        exit 1
        ;;
esac

echo -e "${YELLOW}Profile: $PROFILE${NC}"
echo "Threads: $THREADS"
echo "Connections: $CONNECTIONS"
echo "Duration: $DURATION"
echo ""

# Check if wrk is available
if ! command -v wrk &> /dev/null; then
    echo "wrk not found. Try: brew install wrk"
    echo ""
    echo "Falling back to ab (Apache Bench)..."
    echo ""
    
    REQUESTS=$((THREADS * CONNECTIONS * 5))
    ab -t 30 -n $REQUESTS -c $CONNECTIONS http://localhost:8080/api/users
else
    echo -e "${GREEN}Using wrk for load testing...${NC}"
    echo ""
    wrk -t$THREADS -c$CONNECTIONS -d$DURATION http://localhost:8080/api/users
fi
