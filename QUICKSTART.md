# Quick Start Guide

## Setup in 5 Minutes

### 1. Install Dependencies

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Polar from https://lightningpolar.com/
```

### 2. Start Polar Network

1. Open Polar
2. Create a new network with Bitcoin Core
3. Start the network
4. Create a wallet named "default"
5. Note the RPC credentials from the node details

### 3. Configure Application

Option A - Environment Variables (recommended for testing):
```bash
export BITCOIN_RPC_URL="http://127.0.0.1:18443"
export BITCOIN_RPC_USER="polar"
export BITCOIN_RPC_PASSWORD="your_password_from_polar"
export BITCOIN_WALLET_NAME="default"
```

Option B - Config File:
```bash
cp config.example.json config.json
# Edit config.json with your credentials
```

### 4. Build and Run

```bash
# Build
cargo build --release

# Test connection
cargo run -- blockchain-info

# Generate some blocks (regtest only)
ADDRESS=$(cargo run -- new-address 2>/dev/null | tail -1)
cargo run -- rpc generatetoaddress 101 "$ADDRESS"

# Check balance
cargo run -- balance
```

## Common Commands

```bash
# Blockchain info
cargo run -- blockchain-info

# Wallet info
cargo run -- wallet-info

# Get balance
cargo run -- balance

# Generate new address
cargo run -- new-address

# Generic RPC calls
cargo run -- rpc getblockcount
cargo run -- rpc getblockhash 0
cargo run -- rpc getmininginfo
```

## Troubleshooting

**Can't connect?**
- Ensure Polar network is running (green status)
- Check RPC credentials match Polar's display
- Verify port 18443 is not blocked

**Wallet errors?**
- Create a wallet in Polar if you haven't
- Ensure wallet name matches your config

**Build errors?**
- Update Rust: `rustup update`
- Clean and rebuild: `cargo clean && cargo build`
