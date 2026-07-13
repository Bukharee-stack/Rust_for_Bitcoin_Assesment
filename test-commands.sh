#!/bin/bash

# Bitcoin CLI Test Script
# This script tests all implemented commands
# Make sure Polar is running and environment variables are set

set -e

echo "================================"
echo "Bitcoin CLI Test Suite"
echo "================================"
echo ""

# Check if environment variables are set
if [ -z "$BITCOIN_RPC_USER" ] || [ -z "$BITCOIN_RPC_PASSWORD" ]; then
    echo "Error: Please set BITCOIN_RPC_USER and BITCOIN_RPC_PASSWORD environment variables"
    echo ""
    echo "Example:"
    echo "  export BITCOIN_RPC_URL='http://127.0.0.1:18443'"
    echo "  export BITCOIN_RPC_USER='polar'"
    echo "  export BITCOIN_RPC_PASSWORD='your_password'"
    echo "  export BITCOIN_WALLET_NAME='default'"
    exit 1
fi

echo "✓ Environment variables are set"
echo ""

# Test 1: Blockchain Info
echo "Test 1: blockchain-info"
echo "------------------------"
cargo run --quiet -- blockchain-info
echo ""

# Test 2: Wallet Info
echo "Test 2: wallet-info"
echo "-------------------"
cargo run --quiet -- wallet-info
echo ""

# Test 3: Balance
echo "Test 3: balance"
echo "---------------"
cargo run --quiet -- balance
echo ""

# Test 4: New Address
echo "Test 4: new-address"
echo "-------------------"
ADDRESS=$(cargo run --quiet -- new-address 2>/dev/null | tail -1)
echo "Generated address: $ADDRESS"
echo ""

# Test 5: Generic RPC - getblockcount
echo "Test 5: rpc getblockcount"
echo "-------------------------"
cargo run --quiet -- rpc getblockcount
echo ""

# Test 6: Generic RPC - getblockhash
echo "Test 6: rpc getblockhash 0"
echo "-------------------------"
cargo run --quiet -- rpc getblockhash 0
echo ""

# Test 7: Generate blocks (if we have coins to mine)
echo "Test 7: Generate blocks to new address"
echo "---------------------------------------"
cargo run --quiet -- rpc generatetoaddress 5 "$ADDRESS"
echo ""

# Test 8: Check updated balance
echo "Test 8: Updated balance after mining"
echo "------------------------------------"
cargo run --quiet -- balance
echo ""

echo "================================"
echo "All tests completed successfully!"
echo "================================"
