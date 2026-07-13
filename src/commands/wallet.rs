use crate::error::Result;
use crate::rpc::RpcClient;
use colored::Colorize;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct WalletInfo {
    pub walletname: String,
    pub balance: f64,
    pub unconfirmed_balance: f64,
    pub txcount: u64,
}

pub fn wallet_info(client: &RpcClient) -> Result<()> {
    let info: WalletInfo = client.call_typed("getwalletinfo", vec![])?;

    println!("\n{}", "Wallet Information".bold().cyan());
    println!("{}", "=".repeat(50).cyan());
    println!("{:<25} {}", "Wallet Name:".bold(), info.walletname.green());
    println!("{:<25} {} BTC", "Balance:".bold(), format!("{:.8}", info.balance).green());
    println!(
        "{:<25} {} BTC",
        "Unconfirmed Balance:".bold(),
        format!("{:.8}", info.unconfirmed_balance).green()
    );
    println!("{:<25} {}", "Transactions:".bold(), info.txcount.to_string().green());
    println!();

    Ok(())
}

pub fn balance(client: &RpcClient) -> Result<()> {
    let balance: f64 = client.call_typed("getbalance", vec![])?;

    println!("\n{}", "Wallet Balance".bold().cyan());
    println!("{}", "=".repeat(50).cyan());
    println!("{} BTC", format!("{:.8}", balance).green().bold());
    println!();

    Ok(())
}
