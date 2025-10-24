use std::sync::Arc;

use raydium_sdk::liquidity::v4::RaydiumLiquidityPoolV4;
use reqwest::Client;
use serde_json::Value;
use solana_client::nonblocking::rpc_client::RpcClient;

pub struct RaydiumPriceFeed {
    rpc_client: Arc<RpcClient>,
    raydium_client: raydium_sdk::Raydium,
    client: Client,
}

impl RaydiumPriceFeed {
    pub fn new(rpc_url: &str) -> Self {
        let client = Arc::new(RpcClient::new(rpc_url.to_string()));
        let raydium_client = raydium_sdk::Raydium::new(Arc::clone(&client));
        Self {
            rpc_client: client,
            raydium_client,
            client: Client::new(),
        }
    }
    pub async fn get_price(&self) {
        // let address = "58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2"; //usdc/usdt
        let address = "BZtgQEyS6eXUXicYPHecYQ7PybqodXQMvkjUbP4R8mUU"; //usdc/usdt
        let acc_data = self
            .rpc_client
            .get_account_data(&address.parse().unwrap())
            .await
            .unwrap();
        let pool = bytemuck::from_bytes::<RaydiumLiquidityPoolV4>(
            &acc_data[0..std::mem::size_of::<RaydiumLiquidityPoolV4>()],
        );
        println!(
            "len: {}, result: {:?}, status: {:?}",
            acc_data.len(),
            pool,
            pool.status()
        );
    }
    pub async fn get_price_from_api(&self) {
        let resp = self
            .client
            .get(format!(
                "{}{}",
                super::PRICING_URL,
                // "BZtgQEyS6eXUXicYPHecYQ7PybqodXQMvkjUbP4R8mUU"
                "Du2NoLnhQnUqy4DUDicawmBhT2JPgG5wxmT7dMviE3EG"
            ))
            .send()
            .await
            .unwrap();
        let text = resp.json::<Value>().await.unwrap();
        let get_price = text
            .get("data")
            .and_then(|x| x.as_array())
            .and_then(|x| x.first())
            .and_then(|x| x.as_object())
            .and_then(|x| x.get("price"))
            .and_then(|x| x.as_f64());
        println!("price: {:?}", get_price);
    }
}

#[cfg(test)]
mod test {

    use crate::raydium::{SOLANA_RPC_MAINNET, price_feed::RaydiumPriceFeed};

    #[tokio::test]
    async fn get_price() {
        let price_feed = RaydiumPriceFeed::new(SOLANA_RPC_MAINNET);
        price_feed.get_price().await;
    }

    #[tokio::test]
    async fn get_price_from_api() {
        let price_feed = RaydiumPriceFeed::new(SOLANA_RPC_MAINNET);
        price_feed.get_price_from_api().await;
    }
}
