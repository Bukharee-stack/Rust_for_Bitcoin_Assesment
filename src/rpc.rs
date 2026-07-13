use crate::config::Config;
use crate::error::{BitcoinCliError, Result};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize)]
struct RpcRequest {
    jsonrpc: String,
    id: String,
    method: String,
    params: Vec<Value>,
}

#[derive(Debug, Deserialize)]
struct RpcResponse<T> {
    result: Option<T>,
    error: Option<RpcErrorResponse>,
}

#[derive(Debug, Deserialize)]
struct RpcErrorResponse {
    code: i32,
    message: String,
}

pub struct RpcClient {
    client: Client,
    config: Config,
}

impl RpcClient {
    pub fn new(config: Config) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    /// Execute a generic RPC call and return the raw JSON result
    pub fn call(&self, method: &str, params: Vec<Value>) -> Result<Value> {
        let url = if method.starts_with("get")
            || method.starts_with("list")
            || method == "getblockchaininfo"
            || method == "getwalletinfo"
            || method == "getnewaddress"
            || method == "getbalance"
        {
            // Wallet RPC methods need the wallet endpoint
            if method == "getwalletinfo" || method == "getnewaddress" || method == "getbalance" {
                let wallet_name = self.config.wallet_name.as_deref().unwrap_or("default");
                format!("{}/wallet/{}", self.config.rpc_url, wallet_name)
            } else {
                self.config.rpc_url.clone()
            }
        } else {
            self.config.rpc_url.clone()
        };

        let request = RpcRequest {
            jsonrpc: "1.0".to_string(),
            id: "bitcoin-cli".to_string(),
            method: method.to_string(),
            params,
        };

        let response = self
            .client
            .post(&url)
            .basic_auth(&self.config.rpc_user, Some(&self.config.rpc_password))
            .json(&request)
            .send();

        let response = match response {
            Ok(resp) => resp,
            Err(e) => {
                if e.is_connect() {
                    return Err(BitcoinCliError::ConnectionError(
                        "Failed to connect to Bitcoin Core. Make sure the node is running.".to_string(),
                    ));
                } else if e.is_status() {
                    return Err(BitcoinCliError::InvalidCredentials);
                } else {
                    return Err(BitcoinCliError::RequestFailed(e));
                }
            }
        };

        let rpc_response: RpcResponse<Value> = response.json()?;

        if let Some(error) = rpc_response.error {
            // Check for specific error codes
            if error.code == -18 {
                return Err(BitcoinCliError::WalletNotFound(error.message));
            } else if error.code == -32601 {
                return Err(BitcoinCliError::InvalidMethod(error.message));
            } else if error.code == -1 || error.code == -8 {
                return Err(BitcoinCliError::InvalidParameters(error.message));
            } else {
                return Err(BitcoinCliError::RpcError {
                    code: error.code,
                    message: error.message,
                });
            }
        }

        rpc_response
            .result
            .ok_or_else(|| BitcoinCliError::MissingField("result".to_string()))
    }

    /// Execute a typed RPC call with deserialization
    pub fn call_typed<T: for<'de> Deserialize<'de>>(
        &self,
        method: &str,
        params: Vec<Value>,
    ) -> Result<T> {
        let result = self.call(method, params)?;
        serde_json::from_value(result).map_err(BitcoinCliError::JsonError)
    }
}
