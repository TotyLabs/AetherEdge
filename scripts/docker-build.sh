#!/bin/bash

echo "Building Docker image..."
docker build -t aetheredge:latest .

echo "✓ Docker image built: aetheredge:latest"
