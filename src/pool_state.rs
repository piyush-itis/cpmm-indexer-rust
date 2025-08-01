use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

// Constants for token addresses
pub const WSOL_MINT_ADDRESS: &str = "So11111111111111111111111111111111111111112";
pub const USDC_MINT_ADDRESS: &str = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";
pub const RAYDIUM_CPMM_PROGRAM: &str = "CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK";
pub const WSOL_USDC_POOL: &str = "HhRA2S8LrDFi8cWNXhCSXre31RgLkTFMj7bM1FK99CaZ";

// RPC endpoints
pub const WS_URL: &str = "wss://api.mainnet-beta.solana.com/";
pub const HTTP_URL: &str = "https://api.mainnet-beta.solana.com";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolState {
    pub id: Option<i32>,
    pub timestamp: DateTime<Utc>,
    pub wsol_usdc_price: f64,
    pub total_wsol_liquidity: f64,
    pub total_usdc_liquidity: f64,
    pub wsol_mint_address: String,
    pub usdc_mint_address: String,
    pub pool_address: String,
    pub last_update: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolOperation {
    pub id: Option<i32>,
    pub transaction_signature: String,
    pub operation_type: String,
    pub timestamp: DateTime<Utc>,
    pub wsol_amount: Option<f64>,
    pub usdc_amount: Option<f64>,
    pub trader_address: Option<String>,
    pub fee_paid: Option<f64>,
    pub compute_units_consumed: Option<u64>,
    pub pool_address: String,
}

#[derive(Debug)]
pub struct ParsedOperation {
    pub operation_type: String,
    pub token_amounts: HashMap<String, u64>,
    pub trader_address: Option<String>,
    pub timestamp: i64,
    pub transaction_signature: String,
}

#[derive(Debug)]
pub struct TokenBalanceChange {
    pub mint: String,
    pub owner: String,
    pub pre_balance: u64,
    pub post_balance: u64,
    pub change: i64,
}

impl PoolState {
    pub fn new(
        wsol_usdc_price: f64,
        total_wsol_liquidity: f64,
        total_usdc_liquidity: f64,
        pool_address: String,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            timestamp: now,
            wsol_usdc_price,
            total_wsol_liquidity,
            total_usdc_liquidity,
            wsol_mint_address: WSOL_MINT_ADDRESS.to_string(),
            usdc_mint_address: USDC_MINT_ADDRESS.to_string(),
            pool_address,
            last_update: now,
        }
    }

    pub fn update_liquidity(&mut self, wsol_liquidity: f64, usdc_liquidity: f64) {
        self.total_wsol_liquidity = wsol_liquidity;
        self.total_usdc_liquidity = usdc_liquidity;
        self.last_update = Utc::now();
    }

    pub fn update_price(&mut self, price: f64) {
        self.wsol_usdc_price = price;
        self.last_update = Utc::now();
    }

    pub fn calculate_price_from_liquidity(&mut self) {
        if self.total_usdc_liquidity > 0.0 && self.total_wsol_liquidity > 0.0 {
            self.wsol_usdc_price = self.total_usdc_liquidity / self.total_wsol_liquidity;
            self.last_update = Utc::now();
        }
    }
}

impl PoolOperation {
    pub fn new(
        transaction_signature: String,
        operation_type: String,
        timestamp: DateTime<Utc>,
        pool_address: String,
    ) -> Self {
        Self {
            id: None,
            transaction_signature,
            operation_type,
            timestamp,
            wsol_amount: None,
            usdc_amount: None,
            trader_address: None,
            fee_paid: None,
            compute_units_consumed: None,
            pool_address,
        }
    }

    pub fn with_token_amounts(mut self, wsol_amount: Option<f64>, usdc_amount: Option<f64>) -> Self {
        self.wsol_amount = wsol_amount;
        self.usdc_amount = usdc_amount;
        self
    }

    pub fn with_trader_address(mut self, trader_address: Option<String>) -> Self {
        self.trader_address = trader_address;
        self
    }

    pub fn with_metadata(mut self, fee_paid: Option<f64>, compute_units: Option<u64>) -> Self {
        self.fee_paid = fee_paid;
        self.compute_units_consumed = compute_units;
        self
    }
}

impl ParsedOperation {
    pub fn new(transaction_signature: String, timestamp: i64) -> Self {
        Self {
            operation_type: "Unknown".to_string(),
            token_amounts: HashMap::new(),
            trader_address: None,
            timestamp,
            transaction_signature,
        }
    }

    pub fn set_operation_type(&mut self, operation_type: String) {
        self.operation_type = operation_type;
    }

    pub fn add_token_amount(&mut self, token: String, amount: u64) {
        self.token_amounts.insert(token, amount);
    }

    pub fn set_trader_address(&mut self, address: Option<String>) {
        self.trader_address = address;
    }
}

impl TokenBalanceChange {
    pub fn new(mint: String, owner: String, pre_balance: u64, post_balance: u64) -> Self {
        let change = post_balance as i64 - pre_balance as i64;
        Self {
            mint,
            owner,
            pre_balance,
            post_balance,
            change,
        }
    }

    pub fn is_wsol(&self) -> bool {
        self.mint == WSOL_MINT_ADDRESS
    }

    pub fn is_usdc(&self) -> bool {
        self.mint == USDC_MINT_ADDRESS
    }

    pub fn get_change_in_tokens(&self) -> f64 {
        self.change as f64 / 1e9 // Convert from raw units to token units
    }
}

pub fn is_pool_state_change(log: &str) -> bool {
    let pool_operations = [
        "swap",           // Token swaps
        "add_liquidity",  // Adding liquidity
        "remove_liquidity", // Removing liquidity
        "initialize",     // Pool initialization
        "update",         // Pool updates
        "mint",          // LP token minting
        "burn",          // LP token burning
        "transfer",      // Token transfers within pool
        "sync",          // Pool synchronization
    ];

    let log_lower = log.to_lowercase();
    pool_operations.iter().any(|op| log_lower.contains(op))
}

pub fn extract_token_amount(token_amounts: &HashMap<String, u64>, token: &str) -> Option<f64> {
    // Look for various possible keys for the token amount
    let possible_keys = [
        format!("{}_amount", token),
        format!("amount_{}", token),
        format!("{}_change", token),
        format!("change_{}", token),
        token.to_string(),
    ];

    for key in &possible_keys {
        if let Some(amount) = token_amounts.get(key) {
            return Some(*amount as f64 / 1e9); // Convert from raw units to token units
        }
    }
    None
} 