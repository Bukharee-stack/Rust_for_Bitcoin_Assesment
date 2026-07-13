use crate::error::Result;
use crate::rpc::RpcClient;
use colored::Colorize;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct BlockchainInfo {
    pub chain: String,
    pub blocks: u64,
    pub headers: u64,
    pub difficulty: f64,
    pub verificationprogress: f64,
}

pub fn blockchain_info(client: &RpcClient) -> Result<()> {
    let info: BlockchainInfo = client.call_typed("getblockchaininfo", vec![])?;

    println!("\n{}", "Blockchain Information".bold().cyan());
    println!("{}", "=".repeat(50).cyan());
    println!("{:<25} {}", "Chain:".bold(), info.chain.green());
    println!("{:<25} {}", "Blocks:".bold(), info.blocks.to_string().green());
    println!("{:<25} {}", "Headers:".bold(), info.headers.to_string().green());
    println!("{:<25} {}", "Difficulty:".bold(), format!("{:.2}", info.difficulty).green());
    println!(
        "{:<25} {}",
        "Verification Progress:".bold(),
        format!("{:.2}%", info.verificationprogress * 100.0).green()
    );
    println!();

    Ok(())
}
