use crate::error::{BitcoinCliError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub rpc_url: String,
    pub rpc_user: String,
    pub rpc_password: String,
    pub wallet_name: Option<String>,
}

impl Config {
    /// Load configuration from environment variables, config file, or CLI args
    pub fn load(
        url: Option<String>,
        user: Option<String>,
        password: Option<String>,
        config_file: Option<String>,
    ) -> Result<Self> {
        // Priority: CLI args > Config file > Environment variables
        
        // Try loading from config file first
        if let Some(file_path) = config_file {
            if Path::new(&file_path).exists() {
                return Self::from_file(&file_path);
            } else {
                return Err(BitcoinCliError::ConfigError(format!(
                    "Config file not found: {}",
                    file_path
                )));
            }
        }

        // Try environment variables
        let rpc_url = url
            .or_else(|| std::env::var("BITCOIN_RPC_URL").ok())
            .unwrap_or_else(|| "http://127.0.0.1:18443".to_string());

        let rpc_user = user
            .or_else(|| std::env::var("BITCOIN_RPC_USER").ok())
            .ok_or_else(|| {
                BitcoinCliError::ConfigError(
                    "RPC username not provided. Set via --rpc-user, BITCOIN_RPC_USER env var, or config file".to_string()
                )
            })?;

        let rpc_password = password
            .or_else(|| std::env::var("BITCOIN_RPC_PASSWORD").ok())
            .ok_or_else(|| {
                BitcoinCliError::ConfigError(
                    "RPC password not provided. Set via --rpc-password, BITCOIN_RPC_PASSWORD env var, or config file".to_string()
                )
            })?;

        let wallet_name = std::env::var("BITCOIN_WALLET_NAME").ok();

        Ok(Config {
            rpc_url,
            rpc_user,
            rpc_password,
            wallet_name,
        })
    }

    fn from_file(path: &str) -> Result<Self> {
        let contents = fs::read_to_string(path).map_err(|e| {
            BitcoinCliError::ConfigError(format!("Failed to read config file: {}", e))
        })?;

        serde_json::from_str(&contents).map_err(|e| {
            BitcoinCliError::ConfigError(format!("Failed to parse config file: {}", e))
        })
    }
}
