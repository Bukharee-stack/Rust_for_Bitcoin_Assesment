# Bitcoin CLI - Rust Implementation

A command-line application written in Rust that communicates with Bitcoin Core nodes via JSON-RPC. Designed for use with Regtest networks running on Polar.

## Features

- ✅ Blockchain information retrieval
- ✅ Wallet management and balance checking
- ✅ Address generation
- ✅ Generic RPC command execution
- ✅ Multiple configuration methods (env vars, config file, CLI flags)
- ✅ Strongly-typed responses with proper error handling
- ✅ Pretty terminal output with colors
- ✅ Modular, idiomatic Rust code structure

## Project Structure

```
src/
├── main.rs           # Entry point and application orchestration
├── cli.rs            # Command-line interface definitions using clap
├── rpc.rs            # Bitcoin Core JSON-RPC client
├── config.rs         # Configuration management
├── error.rs          # Custom error types
└── commands/
    ├── mod.rs        # Commands module
    ├── blockchain.rs # Blockchain info commands
    ├── wallet.rs     # Wallet-related commands
    └── address.rs    # Address generation
```

## Installation

### Prerequisites

1. **Rust**: Install from [rustup.rs](https://rustup.rs/)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Polar**: Bitcoin network simulator for local development
   - Download from [lightningpolar.com](https://lightningpolar.com/)
   - Or install via package manager:
     ```bash
     # macOS
     brew install --cask polar
     
     # Linux (AppImage available on website)
     ```

### Building the Application

```bash
cargo build --release
```

## Setting Up Polar and Bitcoin Core

### 1. Install and Launch Polar

Download and install Polar from [lightningpolar.com](https://lightningpolar.com/).

### 2. Create a Bitcoin Core Node

1. Open Polar
2. Click "Create Network"
3. Give your network a name (e.g., "bitcoin-test")
4. Add a Bitcoin Core node:
   - Click the "+" button
   - Select "Bitcoin Core"
   - Choose the latest version
5. Click "Create Network"

### 3. Start the Network


1. Click the "Start" button in Polar
2. Wait for the Bitcoin Core node to fully start (status should be green)

### 4. Get RPC Credentials

1. In Polar, click on your Bitcoin Core node
2. In the right panel, you'll see the RPC credentials:
   - **RPC Host**: Usually `127.0.0.1`
   - **RPC Port**: Usually `18443` for regtest
   - **RPC User**: Copy this value
   - **RPC Password**: Copy this value

The full RPC URL will be: `http://127.0.0.1:18443`

### 5. Create a Wallet

Bitcoin Core requires a wallet to be loaded for wallet-related commands:

1. In Polar, click on your Bitcoin Core node
2. Go to the "Actions" tab
3. Click "Create Wallet"
4. Enter a wallet name (e.g., "default")
5. Click "Create"

## Configuration

The application supports three configuration methods (in order of precedence):

### 1. Command-Line Flags

```bash
cargo run -- --rpc-url http://127.0.0.1:18443 \
             --rpc-user polar \
             --rpc-password polar123 \
             --wallet default \
             blockchain-info
```

### 2. Environment Variables

```bash
export BITCOIN_RPC_URL="http://127.0.0.1:18443"
export BITCOIN_RPC_USER="polar"
export BITCOIN_RPC_PASSWORD="polar123"
export BITCOIN_WALLET_NAME="default"

cargo run -- blockchain-info
```

### 3. Configuration File

Create a `config.json` file:

```json
{
  "rpc_url": "http://127.0.0.1:18443",
  "rpc_user": "polar",
  "rpc_password": "polar123",
  "wallet_name": "default"
}
```

Then run:

```bash
cargo run -- --config config.json blockchain-info
```

## Usage

### Blockchain Information

Display chain, blocks, headers, difficulty, and verification progress:

```bash
cargo run -- blockchain-info
```

**Example Output:**
```
Blockchain Information
==================================================
Chain:                    regtest
Blocks:                   101
Headers:                  101
Difficulty:               0.00
Verification Progress:    100.00%
```

### Wallet Information

Display wallet name, balance, unconfirmed balance, and transaction count:

```bash
cargo run -- wallet-info
```

**Example Output:**
```
Wallet Information
==================================================
Wallet Name:              default
Balance:                  50.00000000 BTC
Unconfirmed Balance:      0.00000000 BTC
Transactions:             1
```

### Balance

Display only the wallet balance:

```bash
cargo run -- balance
```

**Example Output:**
```
Wallet Balance
==================================================
50.00000000 BTC
```

### New Address

Generate a new receiving address:

```bash
cargo run -- new-address
```

**Example Output:**
```
New Address Generated
==================================================
bcrt1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh
```

### Generic RPC Commands

Execute any Bitcoin Core RPC method with arbitrary parameters:

```bash
# Get block count
cargo run -- rpc getblockcount

# Get block hash at specific height
cargo run -- rpc getblockhash 100

# Get block details
cargo run -- rpc getblock 0f9188f13cb7b2c71f2a335e3a4fc328bf5beb436012afca590b1a11466e2206

# Get mining info
cargo run -- rpc getmininginfo

# Generate blocks (regtest only)
cargo run -- rpc generatetoaddress 10 bcrt1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh
```

**Example Output:**
```
RPC Result
==================================================
{
  "blocks": 101,
  "currentblockweight": 0,
  "currentblocktx": 0,
  "difficulty": 4.656542373906925e-10,
  "networkhashps": 0.0,
  "pooledtx": 0,
  "chain": "regtest"
}
```

## Error Handling

The application handles various error scenarios gracefully:

- **Connection failures**: Clear message when Bitcoin Core is unreachable
- **Invalid credentials**: Authentication error when RPC credentials are wrong
- **Wallet not found**: Helpful message when wallet isn't loaded
- **Invalid RPC method**: Validation for non-existent RPC methods
- **Invalid parameters**: Type checking and parameter validation
- **Missing configuration**: Descriptive errors for configuration issues

Example error outputs:

```bash
# Connection error
Error: Failed to connect to Bitcoin Core. Make sure the node is running.

# Invalid credentials
Error: Invalid credentials

# Wallet not found
Error: Wallet not found or not loaded: Wallet not found

# Invalid method
Error: Invalid RPC method: Method not found
```

## Design Decisions

### Architecture

1. **Modular Structure**: Commands are separated into individual modules for maintainability
2. **Type Safety**: Strong typing for RPC responses where possible, with fallback to generic JSON
3. **Error Handling**: Custom error types using `thiserror` for clear, actionable error messages
4. **Configuration Flexibility**: Multiple configuration methods to support different workflows

### Dependencies

- **clap**: Industry-standard CLI parsing with derive macros
- **serde/serde_json**: Robust serialization for JSON-RPC
- **reqwest**: Reliable HTTP client with blocking mode for simplicity
- **anyhow**: Flexible error handling for main function
- **thiserror**: Ergonomic custom error types
- **colored**: Pretty terminal output

### RPC Client Design


The RPC client provides two methods:
- `call()`: Returns raw JSON for maximum flexibility
- `call_typed()`: Deserializes into strongly-typed structs for type safety

Wallet-specific RPC calls automatically route to the `/wallet/{name}` endpoint.

## Testing

### Manual Testing Checklist

With Polar running and a wallet created:

1. **Blockchain Info**:
   ```bash
   cargo run -- blockchain-info
   ```

2. **Wallet Info**:
   ```bash
   cargo run -- wallet-info
   ```

3. **Balance**:
   ```bash
   cargo run -- balance
   ```

4. **New Address**:
   ```bash
   cargo run -- new-address
   ```

5. **Generic RPC - Get Block Count**:
   ```bash
   cargo run -- rpc getblockcount
   ```

6. **Generic RPC - Get Block Hash**:
   ```bash
   cargo run -- rpc getblockhash 0
   ```

7. **Generic RPC - Generate Blocks** (regtest only):
   ```bash
   # First generate an address
   ADDRESS=$(cargo run -- new-address 2>/dev/null | tail -1)
   
   # Generate 10 blocks to that address
   cargo run -- rpc generatetoaddress 10 "$ADDRESS"
   ```

### Error Testing

1. **Wrong credentials**:
   ```bash
   cargo run -- --rpc-password wrong blockchain-info
   ```

2. **Node not running**:
   ```bash
   # Stop Polar network first
   cargo run -- blockchain-info
   ```

3. **Invalid RPC method**:
   ```bash
   cargo run -- rpc invalidmethod
   ```

4. **Wallet not loaded**:
   ```bash
   # Use a non-existent wallet name
   cargo run -- --wallet nonexistent wallet-info
   ```

## Bonus Features Implemented

✅ **Pretty Terminal Output**: Colored output using the `colored` crate
✅ **Configuration File Support**: JSON-based config files
✅ **Modular RPC Client**: Reusable abstraction with typed and untyped methods
✅ **Multiple Configuration Methods**: CLI flags, env vars, and config files

## Future Enhancements

Potential additions for production use:

- [ ] Unit tests with mocked RPC responses
- [ ] Integration tests with regtest Bitcoin Core
- [ ] Async implementation using Tokio
- [ ] Structured logging with `tracing`
- [ ] Multi-wallet support with wallet switching
- [ ] Transaction creation and signing
- [ ] Block explorer functionality
- [ ] PSBT support

## Troubleshooting

### "Failed to connect to Bitcoin Core"

- Ensure Polar is running and the network is started
- Verify the RPC URL is correct (usually `http://127.0.0.1:18443`)
- Check if another application is using port 18443

### "Invalid credentials"

- Double-check RPC username and password from Polar
- Credentials are case-sensitive

### "Wallet not found or not loaded"

- Create a wallet in Polar
- Or load an existing wallet using the Polar UI
- Ensure the wallet name matches the one in your configuration

### RPC connection timeout

- Bitcoin Core might still be starting up
- Wait a few seconds and try again
- Check Polar logs for any errors

## License

This project is created as a take-home assessment for educational purposes.

## References

- [Bitcoin Core RPC Documentation](https://developer.bitcoin.org/reference/rpc/)
- [Polar Documentation](https://github.com/jamaljsr/polar)
- [Rust Programming Language](https://www.rust-lang.org/)
