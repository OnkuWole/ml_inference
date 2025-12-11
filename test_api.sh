#!/bin/bash

# API Test Script for ML Inference API
# This script demonstrates how to interact with the API

API_URL="http://localhost:3000"

echo "===== ML Inference API Test Script ====="
echo ""

# Test 1: Health Check
echo "1. Testing health endpoint..."
curl -s "${API_URL}/health" | jq .
echo -e "\n"

# Test 2: Submit prediction
echo "2. Submitting prediction request..."
RESPONSE=$(curl -s -X POST "${API_URL}/predict" \
  -H "Content-Type: application/json" \
  -d '{"input": [1.0, 2.0, 3.0, 4.0, 5.0]}')

echo "$RESPONSE" | jq .
REQUEST_ID=$(echo "$RESPONSE" | jq -r '.request_id')
echo "Request ID: $REQUEST_ID"
echo -e "\n"

# Test 3: Wait a bit for processing
echo "3. Waiting for inference to complete..."
sleep 1
echo -e "\n"

# Test 4: Get result
echo "4. Retrieving prediction result..."
curl -s "${API_URL}/predict/${REQUEST_ID}" | jq .
echo -e "\n"

# Test 5: Submit multiple requests
echo "5. Submitting batch of requests..."
for i in {1..5}; do
  RESPONSE=$(curl -s -X POST "${API_URL}/predict" \
    -H "Content-Type: application/json" \
    -d "{\"input\": [$i.0, $(($i+1)).0, $(($i+2)).0, $(($i+3)).0, $(($i+4)).0]}")
  echo "Request $i: $(echo "$RESPONSE" | jq -r '.request_id')"
done
echo -e "\n"

# Test 6: Invalid input (wrong length)
echo "6. Testing validation (wrong length)..."
curl -s -X POST "${API_URL}/predict" \
  -H "Content-Type: application/json" \
  -d '{"input": [1.0, 2.0, 3.0]}' | jq .
echo -e "\n"

# Test 7: Invalid input (out of range)
echo "7. Testing validation (out of range)..."
curl -s -X POST "${API_URL}/predict" \
  -H "Content-Type: application/json" \
  -d '{"input": [1.0, 2.0, 3.0, 4.0, 200.0]}' | jq .
echo -e "\n"

# Test 8: Check metrics
echo "8. Checking metrics..."
curl -s "${API_URL}/metrics" | head -n 20
echo -e "\n"

echo "===== Test Complete ====="

