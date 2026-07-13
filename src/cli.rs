use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "bitcoin-cli")]
#[command(author = "Bitcoin CLI")]
#[command(version = "0.1.0")]
#[command(about = "A Rust CLI for interacting with Bitcoin Core via JSON-RPC", long_about = None)]
pub struct Cli {
    /// Bitcoin Core RPC URL
    #[arg(long, env = "BITCOIN_RPC_URL")]
    pub rpc_url: Option<String>,

    /// Bitcoin Core RPC username
    #[arg(long, env = "BITCOIN_RPC_USER")]
    pub rpc_user: Option<String>,

    /// Bitcoin Core RPC password
    #[arg(long, env = "BITCOIN_RPC_PASSWORD")]
    pub rpc_password: Option<String>,

    /// Path to configuration file
    #[arg(long)]
    pub config: Option<String>,

    /// Wallet name (optional)
    #[arg(long, env = "BITCOIN_WALLET_NAME")]
    pub wallet: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Display blockchain information
    BlockchainInfo,

    /// Display wallet information
    WalletInfo,

    /// Display wallet balance
    Balance,

    /// Generate a new receiving address
    NewAddress,

    /// Execute a generic RPC command
    Rpc {
        /// RPC method name
        method: String,

        /// RPC method parameters (JSON values)
        #[arg(value_parser = parse_json_arg)]
        params: Vec<serde_json::Value>,
    },
}

fn parse_json_arg(s: &str) -> Result<serde_json::Value, String> {
    // Try to parse as JSON first
    if let Ok(value) = serde_json::from_str(s) {
        return Ok(value);
    }

    // If it's a number, parse as number
    if let Ok(num) = s.parse::<i64>() {
        return Ok(serde_json::json!(num));
    }

    if let Ok(num) = s.parse::<f64>() {
        return Ok(serde_json::json!(num));
    }

    // If it's a boolean
    if s == "true" || s == "false" {
        return Ok(serde_json::json!(s == "true"));
    }

    // Otherwise, treat as string
    Ok(serde_json::json!(s))
}
