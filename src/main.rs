use anyhow::Result;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_commitment_config::CommitmentConfig;
use solana_sdk::{
    native_token::LAMPORTS_PER_SOL,
    signer::{Signer, keypair::Keypair},
};

#[tokio::main]
async fn main() -> Result<()> {
    let keypair = Keypair::new();
    let pubkey = keypair.pubkey();
    
    println!("Public Key: {pubkey}",);

    // Create a connection to Solana cluster
    let connection = RpcClient::new_with_commitment(
        "http://localhost:8899".to_string(),
        CommitmentConfig::confirmed(),
    );

    let signature = connection
        .request_airdrop(&pubkey, LAMPORTS_PER_SOL)
        .await?;

    connection.confirm_transaction(&signature).await?;

    let account_info = connection.get_account(&pubkey).await;
    println!("{account_info:#?}");

    Ok(())
}
