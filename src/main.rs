mod cli;
mod commands;
mod config;
mod error;
mod rpc;

use clap::Parser;
use cli::{Cli, Commands};
use colored::Colorize;
use config::Config;
use error::BitcoinCliError;
use rpc::RpcClient;

fn main() {
    if let Err(e) = run() {
        eprintln!("{} {}", "Error:".red().bold(), e);
        std::process::exit(1);
    }
}

fn run() -> Result<(), BitcoinCliError> {
    let cli = Cli::parse();

    // Load configuration
    let mut config = Config::load(
        cli.rpc_url,
        cli.rpc_user,
        cli.rpc_password,
        cli.config,
    )?;

    // Override wallet name if provided via CLI
    if let Some(wallet) = cli.wallet {
        config.wallet_name = Some(wallet);
    }

    // Create RPC client
    let client = RpcClient::new(config);

    // Execute command
    match cli.command {
        Commands::BlockchainInfo => {
            commands::blockchain::blockchain_info(&client)?;
        }
        Commands::WalletInfo => {
            commands::wallet::wallet_info(&client)?;
        }
        Commands::Balance => {
            commands::wallet::balance(&client)?;
        }
        Commands::NewAddress => {
            commands::address::new_address(&client)?;
        }
        Commands::Rpc { method, params } => {
            let result = client.call(&method, params)?;
            println!("\n{}", "RPC Result".bold().cyan());
            println!("{}", "=".repeat(50).cyan());
            println!("{}", serde_json::to_string_pretty(&result)?);
            println!();
        }
    }

    Ok(())
}
