use std::sync::Arc;

use solana_client::nonblocking::rpc_client::RpcClient;

pub mod models;
pub mod price_feed;
pub mod swap;

// use anchor_client::solana_client::rpc_client::RpcClient;

const PRICING_URL: &str = "https://api-v3.raydium.io/pools/info/ids?ids=";
const SWAP_URL: &str = "https://transaction-v1.raydium.io";
const MAIN_URL: &str = "https://api-v3.raydium.io";
const SOLANA_RPC_DEVNET: &str = "https://api.devnet.solana.com";
const SOLANA_RPC_MAINNET: &str = "https://api.mainnet-beta.solana.com";
