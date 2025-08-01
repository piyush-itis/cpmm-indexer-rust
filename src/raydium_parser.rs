use solana_transaction_status::EncodedConfirmedTransactionWithStatusMeta;
use base64::Engine;
use crate::pool_state::{ParsedOperation, is_pool_state_change, PoolState};

pub struct RaydiumParser;

impl RaydiumParser {
    pub fn parse_transaction(
        tx_data: &EncodedConfirmedTransactionWithStatusMeta,
        signature: &str,
    ) -> Option<ParsedOperation> {
        let operation = ParsedOperation::new(
            signature.to_string(),
            tx_data.block_time.unwrap_or(0),
        );

        // Print transaction structure for debugging
        println!("  Transaction structure: {:?}", tx_data.transaction.transaction);

        // Try to extract basic transaction info
        match &tx_data.transaction.transaction {
            solana_transaction_status::EncodedTransaction::Json(ui_transaction) => {
                println!("  Transaction format: JSON");
                println!("  UI Transaction: {:?}", ui_transaction);
            },
            _ => {
                println!("  Transaction not in JSON format");
            }
        }

        // Print transaction metadata
        if let Some(meta) = &tx_data.transaction.meta {
            println!("  Transaction metadata:");
            println!("    Fee: {:?}", meta.fee);
            println!("    Pre balances: {:?}", meta.pre_balances);
            println!("    Post balances: {:?}", meta.post_balances);
            println!("    Log messages: {:?}", meta.log_messages);
            println!("    Pre token balances: {:?}", meta.pre_token_balances);
            println!("    Post token balances: {:?}", meta.post_token_balances);
            println!("    Inner instructions: {:?}", meta.inner_instructions);
            println!("    Loaded addresses: {:?}", meta.loaded_addresses);
            println!("    Return data: {:?}", meta.return_data);
            println!("    Compute units consumed: {:?}", meta.compute_units_consumed);
        }

        Some(operation)
    }

    pub fn decode_instruction_data(data_str: &str, operation: &mut ParsedOperation) {
        println!("    Decoding Raydium instruction data...");
        
        // Try to decode base64 data
        if let Ok(decoded_data) = base64::engine::general_purpose::STANDARD.decode(data_str) {
            if decoded_data.len() > 0 {
                let instruction_type = decoded_data[0];
                println!("      Instruction Type ID: {}", instruction_type);
                
                match instruction_type {
                    1 => {
                        println!("      Operation: Swap");
                        operation.set_operation_type("Swap".to_string());
                        if decoded_data.len() >= 9 {
                            let amount_in = u64::from_le_bytes([
                                decoded_data[1], decoded_data[2], decoded_data[3], decoded_data[4],
                                decoded_data[5], decoded_data[6], decoded_data[7], decoded_data[8]
                            ]);
                            operation.add_token_amount("amount_in".to_string(), amount_in);
                            println!("        Amount In: {}", amount_in);
                            
                            if decoded_data.len() >= 17 {
                                let minimum_amount_out = u64::from_le_bytes([
                                    decoded_data[9], decoded_data[10], decoded_data[11], decoded_data[12],
                                    decoded_data[13], decoded_data[14], decoded_data[15], decoded_data[16]
                                ]);
                                operation.add_token_amount("minimum_amount_out".to_string(), minimum_amount_out);
                                println!("        Minimum Amount Out: {}", minimum_amount_out);
                            }
                        }
                    },
                    2 => {
                        println!("      Operation: AddLiquidity");
                        operation.set_operation_type("AddLiquidity".to_string());
                        if decoded_data.len() >= 9 {
                            let max_token_a = u64::from_le_bytes([
                                decoded_data[1], decoded_data[2], decoded_data[3], decoded_data[4],
                                decoded_data[5], decoded_data[6], decoded_data[7], decoded_data[8]
                            ]);
                            operation.add_token_amount("max_token_a".to_string(), max_token_a);
                            println!("        Max Token A: {}", max_token_a);
                            
                            if decoded_data.len() >= 17 {
                                let max_token_b = u64::from_le_bytes([
                                    decoded_data[9], decoded_data[10], decoded_data[11], decoded_data[12],
                                    decoded_data[13], decoded_data[14], decoded_data[15], decoded_data[16]
                                ]);
                                operation.add_token_amount("max_token_b".to_string(), max_token_b);
                                println!("        Max Token B: {}", max_token_b);
                            }
                        }
                    },
                    3 => {
                        println!("      Operation: RemoveLiquidity");
                        operation.set_operation_type("RemoveLiquidity".to_string());
                        if decoded_data.len() >= 9 {
                            let lp_amount = u64::from_le_bytes([
                                decoded_data[1], decoded_data[2], decoded_data[3], decoded_data[4],
                                decoded_data[5], decoded_data[6], decoded_data[7], decoded_data[8]
                            ]);
                            operation.add_token_amount("lp_amount".to_string(), lp_amount);
                            println!("        LP Amount: {}", lp_amount);
                        }
                    },
                    _ => {
                        println!("      Unknown operation type: {}", instruction_type);
                        operation.set_operation_type(format!("Unknown({})", instruction_type));
                        println!("      Raw data: {:?}", decoded_data);
                    }
                }
            }
        } else {
            println!("      Failed to decode base64 instruction data");
        }
    }

    pub fn extract_operation_from_log(log: &str, signature: &str) -> Option<ParsedOperation> {
        if !is_pool_state_change(log) {
            return None;
        }

        let mut operation = ParsedOperation::new(signature.to_string(), 0);
        
        // Try to extract operation type from log content
        let log_lower = log.to_lowercase();
        if log_lower.contains("swap") {
            operation.set_operation_type("Swap".to_string());
        } else if log_lower.contains("add_liquidity") {
            operation.set_operation_type("AddLiquidity".to_string());
        } else if log_lower.contains("remove_liquidity") {
            operation.set_operation_type("RemoveLiquidity".to_string());
        } else if log_lower.contains("initialize") {
            operation.set_operation_type("Initialize".to_string());
        } else if log_lower.contains("update") {
            operation.set_operation_type("Update".to_string());
        } else if log_lower.contains("mint") {
            operation.set_operation_type("Mint".to_string());
        } else if log_lower.contains("burn") {
            operation.set_operation_type("Burn".to_string());
        } else if log_lower.contains("transfer") {
            operation.set_operation_type("Transfer".to_string());
        } else if log_lower.contains("sync") {
            operation.set_operation_type("Sync".to_string());
        }

        Some(operation)
    }

    pub fn display_operation(operation: &ParsedOperation) {
        println!("=== Pool Operation Summary ===");
        println!("Operation Type: {}", operation.operation_type);
        println!("Transaction: {}", operation.transaction_signature);
        println!("Timestamp: {}", operation.timestamp);
        
        if let Some(trader) = &operation.trader_address {
            println!("Trader Address: {}", trader);
        }
        
        if !operation.token_amounts.is_empty() {
            println!("Token Amounts:");
            for (key, amount) in &operation.token_amounts {
                println!("  {}: {}", key, amount);
            }
        }
        
        println!("=============================");
    }

    pub fn display_pool_state(state: &PoolState) {
        println!("=== Current Pool State ===");
        println!("WSOL/USDC Price: ${:.6}", state.wsol_usdc_price);
        println!("WSOL Liquidity: {:.6}", state.total_wsol_liquidity);
        println!("USDC Liquidity: ${:.2}", state.total_usdc_liquidity);
        println!("Last Update: {}", state.last_update);
        println!("=========================");
    }
} 