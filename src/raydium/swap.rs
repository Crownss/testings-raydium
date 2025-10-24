use base64::{Engine as _, engine::general_purpose::STANDARD};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use solana_client::{nonblocking::rpc_client::RpcClient, rpc_config::RpcSendTransactionConfig};
use solana_sdk::{
    hash::Hash,
    message::{AccountMeta, Instruction, VersionedMessage, v0::Message},
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    transaction::VersionedTransaction,
};
use std::{collections::HashMap, str::FromStr, sync::Arc};

#[derive(Serialize, Deserialize, Debug)]
struct SwapInstruction {
    #[serde(rename = "computeUnitPriceMicroLamports")]
    compute_unit: String,
    #[serde(rename = "swapResponse")]
    swap_response: String,
    #[serde(rename = "txVersion")]
    tx_version: String,
    wallet: String,
    #[serde(rename = "wrapSol", skip_serializing_if = "Option::is_none")]
    wrap_sol: Option<bool>,
    #[serde(rename = "unwrapSol", skip_serializing_if = "Option::is_none")]
    unwrap_sol: Option<bool>,
    #[serde(rename = "inputAccount", skip_serializing_if = "Option::is_none")]
    input_account: Option<String>,
    #[serde(rename = "outputAccount", skip_serializing_if = "Option::is_none")]
    output_account: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct SwapCompute {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "version")]
    pub version: String, // 'V0' | 'V1'
    #[serde(rename = "openTime")]
    pub open_time: Option<String>,
    #[serde(rename = "msg")]
    pub msg: Option<String>,
    #[serde(rename = "data")]
    pub data: SwapComputeData,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct SwapComputeData {
    #[serde(rename = "swapType")]
    pub swap_type: String, // 'BaseIn' | 'BaseOut'
    #[serde(rename = "inputMint")]
    pub input_mint: String,
    #[serde(rename = "inputAmount")]
    pub input_amount: String,
    #[serde(rename = "outputMint")]
    pub output_mint: String,
    #[serde(rename = "outputAmount")]
    pub output_amount: String,
    #[serde(rename = "otherAmountThreshold")]
    pub other_amount_threshold: String,
    #[serde(rename = "referrerAmount")]
    pub referrer_amount: String,
    #[serde(rename = "slippageBps")]
    pub slippage_bps: u32,
    #[serde(rename = "priceImpactPct")]
    pub price_impact_pct: f64,
    #[serde(rename = "routePlan")]
    pub route_plan: Vec<RoutePlan>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct RoutePlan {
    #[serde(rename = "poolId")]
    pub pool_id: String,
    #[serde(rename = "inputMint")]
    pub input_mint: String,
    #[serde(rename = "outputMint")]
    pub output_mint: String,
    #[serde(rename = "feeMint")]
    pub fee_mint: String,
    #[serde(rename = "feeRate")]
    pub fee_rate: u8,
    #[serde(rename = "feeAmount")]
    pub fee_amount: String,
    #[serde(rename = "remainingAccounts")]
    pub remaining_accounts: Vec<String>,
    #[serde(rename = "lastPoolPriceX64")]
    pub last_pool_price_x64: String,
}

struct RaydiumSwap {
    rpc_client: Arc<RpcClient>,
    client: Client,
}

impl RaydiumSwap {
    pub const NATIVE_TOKEN: &'static str = "So11111111111111111111111111111111111111112";
    pub const VERSION_TX: &'static str = "V0"; // 'V0' | 'LEGACY'
    pub fn new() -> Self {
        let rpc_client = Arc::new(RpcClient::new(super::SOLANA_RPC_MAINNET.to_string()));
        Self {
            rpc_client,
            client: Client::new(),
        }
    }
    pub async fn get_swap_fee(&self) -> String {
        let resp = self
            .client
            .get(format!("{}{}", super::MAIN_URL, "/main/auto-fee"))
            .send()
            .await
            .unwrap();
        let response = resp.json::<Value>().await.unwrap();
        response
            .get("data")
            .and_then(|x| x.as_object())
            .and_then(|x| x.get("default"))
            .and_then(|x| x.as_object())
            .and_then(|x| x.get("h"))
            .and_then(|x| x.as_i64())
            .unwrap_or_default()
            .to_string()
    }
    pub async fn compute_swap(
        &self,
        input_mint: &str,
        output_mint: &str,
        amount: &str,
        slippage: u16,
    ) -> SwapCompute {
        let path = "/compute/swap-base-in";
        let mut query = HashMap::new();
        query.insert("inputMint", input_mint.to_string());
        query.insert("outputMint", output_mint.to_string());
        query.insert("amount", amount.to_string());
        query.insert("slippageBps", slippage.to_string());
        query.insert("txVersion", Self::VERSION_TX.to_string());

        let resp = self
            .client
            .get(format!("{}{}", super::SWAP_URL, path))
            .query(&query)
            .send()
            .await
            .unwrap();
        resp.json::<SwapCompute>().await.unwrap()
    }
    pub async fn perform_swap(
        &self,
        swap_compute: SwapCompute,
        wallet_pubkey: Keypair,
        compute_unit: String,
    ) {
        let path = "/transaction/swap-base-in";
        let (is_input_sol, is_output_sol) = (
            swap_compute.data.input_mint == Self::NATIVE_TOKEN,
            swap_compute.data.output_mint == Self::NATIVE_TOKEN,
        );
        let from_token = Pubkey::from_str(&swap_compute.data.input_mint).unwrap();
        let to_token = Pubkey::from_str(&swap_compute.data.output_mint).unwrap();
        let swap_compute_string = serde_json::to_string(&swap_compute).unwrap();
        let body = SwapInstruction {
            compute_unit: compute_unit.to_string(),
            swap_response: swap_compute_string,
            tx_version: Self::VERSION_TX.to_string(),
            wallet: wallet_pubkey.pubkey().to_string(),
            wrap_sol: if is_input_sol {
                Some(true)
            } else {
                None
            },
            unwrap_sol: if is_output_sol {
                Some(true)
            } else {
                None
            },
            input_account: Some(swap_compute.data.input_mint.clone()),
            output_account: if is_output_sol {
                None
            } else {
                Some(swap_compute.data.output_mint.clone())
            },
        };
        let body_to_json = serde_json::to_value(&body).unwrap();
        println!("\nSwap transaction request body: {:?}", body_to_json);

        let resp = self
            .client
            .post(format!("{}{}", super::SWAP_URL, path))
            .json(&body_to_json)
            .send()
            .await
            .unwrap();
        let text = resp.json::<Value>().await.unwrap();
        println!("\nSwap transaction response: {:?}", text);
        let tx_base64 = text
            .get("data")
            .and_then(|x| x.as_object())
            .and_then(|x| x.get("transaction"))
            .and_then(|x| x.as_array())
            .unwrap();
        let transactions: Vec<VersionedTransaction> = tx_base64
            .iter()
            .map(|x| {
                let bytes = STANDARD.decode(x.as_str().unwrap()).unwrap();
                let payer = wallet_pubkey.pubkey();
                let program_id =
                    Pubkey::from_str("routeUGWgWzqBWFcrCfv8tritsqukccJPu3q5GPP3xS").unwrap();
                let account = vec![
                    AccountMeta::new(payer, true),
                    AccountMeta::new(program_id, false),
                    AccountMeta::new(from_token, false),
                    AccountMeta::new(to_token, false),
                ];
                let instruction = Instruction::new_with_bytes(program_id, &bytes, account);
                let recent_blocks = Hash::new_unique();
                let v0_msg = Message::try_compile(&payer, &[instruction], &[], recent_blocks);
                let versioned_msg = VersionedMessage::V0(v0_msg.unwrap());
                VersionedTransaction::try_new(versioned_msg, &[&wallet_pubkey]).unwrap()
            })
            .collect();
        let config_msg = RpcSendTransactionConfig {
            skip_preflight: true,
            preflight_commitment: None,
            encoding: None,
            max_retries: None,
            min_context_slot: None,
        };
        for (i, mut tx) in transactions.into_iter().enumerate() {
            println!("Sending transaction {}", i + 1);
            let message_bytes = tx.message.serialize();
            let signature = wallet_pubkey.sign_message(&message_bytes);
            tx.signatures[0] = signature;
            println!("Signed");
            let sig = self
                .rpc_client
                .send_transaction_with_config(&tx, config_msg)
                .await
                .unwrap();
            self.rpc_client.confirm_transaction(&sig).await.unwrap();
            println!("Transaction {} confirmed: {:?}", i + 1, sig);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn test_raydium_swap() {
        let raydium_swap = RaydiumSwap::new();
        let swap_fee = raydium_swap.get_swap_fee().await;
        println!("Swap fee: {}", swap_fee);
        let swap_compute = raydium_swap
            .compute_swap(
                RaydiumSwap::NATIVE_TOKEN,
                "Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB", //usdt
                "20000000", //0.02 SOL
                100, // 1% slippage
            )
            .await;
        let wallet = Keypair::from_base58_string(
            "my-private-key-in-base58-format-goes-here",
        );
        raydium_swap
            .perform_swap(swap_compute, wallet, swap_fee)
            .await;
    }
}
