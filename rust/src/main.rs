use solana_rpc_test::get_balance; // your crate name here (from Cargo.toml)

fn main() {
    let rpc_url = "https://api.mainnet-beta.solana.com";
    let pubkey = "HyYNVYmnFmi87NsQqWzLJhUTPBKQUfgfhdbBa554nMFF";

    match get_balance(pubkey, rpc_url) {
        Ok(lamports) => println!("Balance: {} lamports", lamports),
        Err(err) => eprintln!("Error fetching balance: {}", err),
    }
}
