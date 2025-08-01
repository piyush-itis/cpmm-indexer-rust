use cpmm_indexer::{
    Database, SolanaWatcher, RaydiumParser,
    pool_state::{PoolState, PoolOperation, ParsedOperation, WSOL_USDC_POOL, extract_token_amount}
};
use chrono::Utc;

fn main() {
    // Initialize database
    let db = match Database::new("raydium_pool.db") {
        Ok(db) => {
            println!("Database initialized successfully");
            db
        },
        Err(e) => {
            eprintln!("Failed to initialize database: {:?}", e);
            return;
        }
    };

    // Test database functionality
    if let Err(e) = test_database_functionality(&db, WSOL_USDC_POOL) {
        eprintln!("Database test failed: {:?}", e);
        return;
    }

    // Initialize Solana watcher
    let watcher = match SolanaWatcher::new() {
        Ok(watcher) => {
            println!("Solana watcher initialized successfully");
            watcher
        },
        Err(e) => {
            eprintln!("Failed to initialize Solana watcher: {:?}", e);
            return;
        }
    };

    // Test Solana connection
    if let Err(e) = watcher.test_connection() {
        eprintln!("Failed to connect to Solana: {:?}", e);
        return;
    }

    // Fetch initial real pool state
    println!("🔍 Fetching initial real pool state from blockchain...");
    match watcher.get_real_pool_state(WSOL_USDC_POOL) {
        Ok(initial_state) => {
            println!("✅ Real pool state fetched!");
            RaydiumParser::display_pool_state(&initial_state);
            
            // Store initial state in database
            if let Err(e) = db.update_pool_state(&initial_state) {
                eprintln!("❌ Failed to store initial pool state: {:?}", e);
            } else {
                println!("💾 Initial pool state stored in database");
            }
        },
        Err(e) => {
            eprintln!("❌ Failed to fetch initial pool state: {:?}", e);
            println!("⚠️  Continuing with monitoring...");
        }
    }

    // Subscribe to logs
    let receiver = match watcher.subscribe_to_logs() {
        Ok(receiver) => receiver,
        Err(e) => {
            eprintln!("Failed to subscribe to logs: {:?}", e);
            return;
        }
    };

    println!("🎯 Raydium CPMM Indexer Started!");
    println!("📊 Monitoring WSOL-USDC pool: {}", WSOL_USDC_POOL);
    println!("💾 Real-time state maintained in SQLite database");
    println!("🔄 Waiting for pool state changes...\n");

    // Main event loop
    for response in receiver {
        for log in response.value.logs {
            if log.contains(WSOL_USDC_POOL) {
                // Try to extract operation from log first
                if let Some(operation) = RaydiumParser::extract_operation_from_log(&log, &response.value.signature) {
                    println!("🔍 Pool state change detected!");
                    println!("📝 Transaction: {}", response.value.signature);
                    println!("📋 Log: {}", log);
                    
                    // Fetch and analyze transaction details
                    if let Ok(tx_data) = watcher.get_transaction(&response.value.signature) {
                        if let Some(mut detailed_operation) = RaydiumParser::parse_transaction(&tx_data, &response.value.signature) {
                            // Merge operation types if we have both
                            if operation.operation_type != "Unknown" {
                                detailed_operation.set_operation_type(operation.operation_type.clone());
                            }
                            
                            RaydiumParser::display_operation(&detailed_operation);
                            
                            // Fetch REAL pool state from blockchain after transaction
                            println!("🔄 Fetching updated real pool state...");
                            match watcher.get_real_pool_state(WSOL_USDC_POOL) {
                                Ok(updated_pool_state) => {
                                    println!("✅ Real-time pool state updated!");
                                    RaydiumParser::display_pool_state(&updated_pool_state);
                                    
                                    // Update pool state in database
                                    if let Err(e) = db.update_pool_state(&updated_pool_state) {
                                        eprintln!("❌ Failed to update pool state in database: {:?}", e);
                                    } else {
                                        println!("💾 Real pool state updated in database");
                                    }
                                },
                                Err(e) => {
                                    eprintln!("❌ Failed to fetch updated pool state: {:?}", e);
                                }
                            }
                            
                            // Store operation in database
                            if let Err(e) = store_operation_in_db(&db, &detailed_operation, WSOL_USDC_POOL) {
                                eprintln!("❌ Failed to store operation in database: {:?}", e);
                            } else {
                                println!("💾 Operation stored in database");
                            }
                        }
                    } else {
                        eprintln!("❌ Failed to fetch transaction data");
                    }
                    
                    println!("{}", "─".repeat(80));
                }
            }
        }
    }
}

fn test_database_functionality(db: &Database, pool_address: &str) -> rusqlite::Result<()> {
    println!("🧪 Testing database functionality...");
    
    // Test 1: Insert a sample pool state
    let sample_pool_state = PoolState::new(
        100.50,
        1000.0,
        100500.0,
        pool_address.to_string(),
    );
    
    db.update_pool_state(&sample_pool_state)?;
    println!("✅ Pool state inserted successfully");
    
    // Test 2: Retrieve the pool state
    if let Some(retrieved_state) = db.get_pool_state(pool_address)? {
        println!("✅ Pool state retrieved successfully");
        println!("  💰 Price: ${:.2}", retrieved_state.wsol_usdc_price);
        println!("  🔸 WSOL Liquidity: {:.2}", retrieved_state.total_wsol_liquidity);
        println!("  💵 USDC Liquidity: ${:.2}", retrieved_state.total_usdc_liquidity);
    } else {
        println!("❌ Failed to retrieve pool state");
    }
    
    // Test 3: Insert a sample operation
    let sample_operation = PoolOperation::new(
        "test_signature_123".to_string(),
        "Swap".to_string(),
        Utc::now(),
        pool_address.to_string(),
    )
    .with_token_amounts(Some(1.5), Some(-150.75))
    .with_trader_address(Some("test_trader_address".to_string()))
    .with_metadata(Some(0.001), Some(200000));
    
    db.insert_pool_operation(&sample_operation)?;
    println!("✅ Sample operation inserted successfully");
    
    // Test 4: Retrieve recent operations
    let recent_operations = db.get_recent_operations(pool_address, 10)?;
    println!("✅ Retrieved {} recent operations", recent_operations.len());
    
    // Test 5: Get operations by type
    let swap_operations = db.get_operations_by_type(pool_address, "Swap")?;
    println!("✅ Retrieved {} swap operations", swap_operations.len());
    
    println!("🎉 Database functionality test completed successfully!");
    Ok(())
}

fn store_operation_in_db(db: &Database, operation: &ParsedOperation, pool_address: &str) -> rusqlite::Result<()> {
    // Convert to database operation
    let db_operation = PoolOperation::new(
        operation.transaction_signature.clone(),
        operation.operation_type.clone(),
        chrono::DateTime::from_timestamp(operation.timestamp, 0).unwrap_or_else(|| Utc::now()),
        pool_address.to_string(),
    )
    .with_token_amounts(
        extract_token_amount(&operation.token_amounts, "wsol"),
        extract_token_amount(&operation.token_amounts, "usdc"),
    )
    .with_trader_address(operation.trader_address.clone());

    // Store in database
    db.insert_pool_operation(&db_operation)?;

    Ok(())
}
