use crate::error::Result;
use crate::rpc::RpcClient;
use colored::Colorize;

pub fn new_address(client: &RpcClient) -> Result<()> {
    let address: String = client.call_typed("getnewaddress", vec![])?;

    println!("\n{}", "New Address Generated".bold().cyan());
    println!("{}", "=".repeat(50).cyan());
    println!("{}", address.green().bold());
    println!();

    Ok(())
}
