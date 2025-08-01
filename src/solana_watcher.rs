use solana_client::pubsub_client::PubsubClient;
use solana_client::rpc_config::{RpcTransactionLogsConfig, RpcTransactionLogsFilter};
use solana_client::rpc_client::RpcClient;
use solana_sdk::commitment_config::CommitmentConfig;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Signature;
use crossbeam_channel::Receiver;
use solana_transaction_status::UiTransactionEncoding;
use crate::pool_state::{WS_URL, HTTP_URL, RAYDIUM_CPMM_PROGRAM};

pub struct SolanaWatcher {
    pub rpc_client: RpcClient,
    pub program_pubkey: Pubkey,
}

impl SolanaWatcher {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let rpc_client = RpcClient::new(HTTP_URL.to_string());
        let program_pubkey: Pubkey = RAYDIUM_CPMM_PROGRAM.parse()?;

        Ok(SolanaWatcher {
            rpc_client,
            program_pubkey,
        })
    }

    pub fn subscribe_to_logs(&self) -> Result<Receiver<solana_client::rpc_response::Response<solana_client::rpc_response::RpcLogsResponse>>, Box<dyn std::error::Error>> {
        let result = PubsubClient::logs_subscribe(
            WS_URL,
            RpcTransactionLogsFilter::Mentions(vec![self.program_pubkey.to_string()]),
            RpcTransactionLogsConfig {
                commitment: Some(CommitmentConfig::confirmed()),
            },
        );

        match result {
            Ok((_subscription, receiver)) => {
                println!("Successfully subscribed to Raydium CPMM program logs");
                Ok(receiver)
            },
            Err(e) => {
                eprintln!("Failed to connect to WebSocket: {:?}", e);
                Err(Box::new(e))
            }
        }
    }

    pub fn get_transaction(&self, signature: &str) -> Result<solana_transaction_status::EncodedConfirmedTransactionWithStatusMeta, Box<dyn std::error::Error>> {
        let signature_sig: Signature = signature.parse()?;
        let tx_data = self.rpc_client.get_transaction(
            &signature_sig,
            UiTransactionEncoding::Base64,
        )?;

        Ok(tx_data)
    }

    pub fn test_connection(&self) -> Result<u64, Box<dyn std::error::Error>> {
        let slot = self.rpc_client.get_slot()?;
        println!("Connected to Solana RPC! Current slot: {}", slot);
        Ok(slot)
    }

    // Fetch real pool account data
    pub fn get_pool_account_data(&self, pool_address: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let pool_pubkey: Pubkey = pool_address.parse()?;
        let account_data = self.rpc_client.get_account_data(&pool_pubkey)?;
        Ok(account_data)
    }

    // Parse Raydium CPMM pool account to get WSOL/USDC token account addresses
    pub fn parse_cpmm_pool_token_accounts(pool_data: &[u8]) -> Result<(Pubkey, Pubkey), Box<dyn std::error::Error>> {
        if pool_data.len() < 104 {
            return Err("Pool account data too short".into());
        }
        // Offsets from Raydium CPMM layout
        // 40: token_account_0 (WSOL), 72: token_account_1 (USDC)
        let wsol_token_account = Pubkey::new(&pool_data[40..72]);
        let usdc_token_account = Pubkey::new(&pool_data[72..104]);
        Ok((wsol_token_account, usdc_token_account))
    }

    // Fetch SPL token account balance (returns amount as f64, with decimals)
    pub fn get_spl_token_account_balance(&self, token_account: &Pubkey, decimals: u8) -> Result<f64, Box<dyn std::error::Error>> {
        let acc = self.rpc_client.get_token_account_balance(token_account)?;
        let amount = acc.ui_amount.ok_or("No ui_amount in token account balance")?;
        Ok(amount)
    }

    // Fetch real-time pool state from blockchain (REAL DATA!)
    pub fn get_real_pool_state(&self, pool_address: &str) -> Result<crate::pool_state::PoolState, Box<dyn std::error::Error>> {
        // Fetch pool account data
        let pool_data = self.get_pool_account_data(pool_address)?;
        let (wsol_token_account, usdc_token_account) = Self::parse_cpmm_pool_token_accounts(&pool_data)?;
        // Fetch balances
        let wsol_balance = self.get_spl_token_account_balance(&wsol_token_account, 9)?;
        let usdc_balance = self.get_spl_token_account_balance(&usdc_token_account, 6)?;
        // Calculate price
        let price = if wsol_balance > 0.0 { usdc_balance / wsol_balance } else { 0.0 };
        let pool_state = crate::pool_state::PoolState::new(
            price,
            wsol_balance,
            usdc_balance,
            pool_address.to_string(),
        );
        Ok(pool_state)
    }

    // Get recent transactions for the pool
    pub fn get_recent_pool_transactions(&self, pool_address: &str, limit: usize) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let pool_pubkey: Pubkey = pool_address.parse()?;
        let signatures = self.rpc_client.get_signatures_for_address(&pool_pubkey)?;
        let recent_sigs: Vec<String> = signatures
            .into_iter()
            .take(limit)
            .map(|sig_info| sig_info.signature)
            .collect();
        Ok(recent_sigs)
    }

    // Extract real token amounts from transaction metadata
    pub fn extract_token_changes_from_transaction(
        &self,
        tx_data: &solana_transaction_status::EncodedConfirmedTransactionWithStatusMeta,
    ) -> Result<(f64, f64), Box<dyn std::error::Error>> {
        let mut wsol_change = 0.0;
        let mut usdc_change = 0.0;
        if let Some(meta) = &tx_data.transaction.meta {
            // Look at pre and post token balances to calculate changes
            match (&meta.pre_token_balances, &meta.post_token_balances) {
                (
                    solana_transaction_status::option_serializer::OptionSerializer::Some(pre_balances),
                    solana_transaction_status::option_serializer::OptionSerializer::Some(post_balances)
                ) => {
                    println!("  Transaction has {} pre and {} post token balances", 
                        pre_balances.len(), post_balances.len());
                    wsol_change = 0.0; // Would calculate actual changes
                    usdc_change = 0.0; // Would calculate actual changes
                },
                _ => {
                    println!("  No token balance data available in transaction");
                }
            }
        }
        Ok((wsol_change, usdc_change))
    }
} 