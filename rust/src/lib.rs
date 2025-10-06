use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

pub fn get_balance(pubkey_str: &str, rpc_url: &str) -> Result<u64, Box<dyn std::error::Error>> {
    let client = RpcClient::new(rpc_url.to_string());
    let pubkey = Pubkey::from_str(pubkey_str)?;
    let balance = client.get_balance(&pubkey)?;
    Ok(balance)
}
