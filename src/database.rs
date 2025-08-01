use rusqlite::{Connection, Result, params};
use std::path::Path;
use crate::pool_state::{PoolState, PoolOperation};

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = Database { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<()> {
        // Create pool_state table
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS pool_state (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                wsol_usdc_price REAL NOT NULL,
                total_wsol_liquidity REAL NOT NULL,
                total_usdc_liquidity REAL NOT NULL,
                wsol_mint_address TEXT NOT NULL,
                usdc_mint_address TEXT NOT NULL,
                pool_address TEXT NOT NULL,
                last_update TEXT NOT NULL,
                UNIQUE(pool_address)
            )",
            [],
        )?;

        // Create pool_operations table
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS pool_operations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                transaction_signature TEXT NOT NULL UNIQUE,
                operation_type TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                wsol_amount REAL,
                usdc_amount REAL,
                trader_address TEXT,
                fee_paid REAL,
                compute_units_consumed INTEGER,
                pool_address TEXT NOT NULL,
                created_at TEXT DEFAULT (datetime('now'))
            )",
            [],
        )?;

        // Create indexes for better performance
        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_pool_operations_timestamp ON pool_operations(timestamp)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_pool_operations_type ON pool_operations(operation_type)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_pool_operations_pool ON pool_operations(pool_address)",
            [],
        )?;

        Ok(())
    }

    // Helper functions for DateTime conversion
    fn datetime_to_string(dt: &chrono::DateTime<chrono::Utc>) -> String {
        dt.to_rfc3339()
    }

    fn string_to_datetime(s: &str) -> Result<chrono::DateTime<chrono::Utc>> {
        chrono::DateTime::parse_from_rfc3339(s)
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .map_err(|e| rusqlite::Error::InvalidParameterName(e.to_string()))
    }

    // Pool State Operations
    pub fn update_pool_state(&self, pool_state: &PoolState) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO pool_state 
             (timestamp, wsol_usdc_price, total_wsol_liquidity, total_usdc_liquidity, 
              wsol_mint_address, usdc_mint_address, pool_address, last_update)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                Self::datetime_to_string(&pool_state.timestamp),
                pool_state.wsol_usdc_price,
                pool_state.total_wsol_liquidity,
                pool_state.total_usdc_liquidity,
                pool_state.wsol_mint_address,
                pool_state.usdc_mint_address,
                pool_state.pool_address,
                Self::datetime_to_string(&pool_state.last_update),
            ],
        )?;
        Ok(())
    }

    pub fn get_pool_state(&self, pool_address: &str) -> Result<Option<PoolState>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, timestamp, wsol_usdc_price, total_wsol_liquidity, total_usdc_liquidity,
                    wsol_mint_address, usdc_mint_address, pool_address, last_update
             FROM pool_state WHERE pool_address = ?"
        )?;

        let mut rows = stmt.query(params![pool_address])?;
        
        if let Some(row) = rows.next()? {
            let timestamp_str: String = row.get(1)?;
            let last_update_str: String = row.get(8)?;
            
            let pool_state = PoolState {
                id: Some(row.get(0)?),
                timestamp: Self::string_to_datetime(&timestamp_str)?,
                wsol_usdc_price: row.get(2)?,
                total_wsol_liquidity: row.get(3)?,
                total_usdc_liquidity: row.get(4)?,
                wsol_mint_address: row.get(5)?,
                usdc_mint_address: row.get(6)?,
                pool_address: row.get(7)?,
                last_update: Self::string_to_datetime(&last_update_str)?,
            };
            Ok(Some(pool_state))
        } else {
            Ok(None)
        }
    }

    // Pool Operations
    pub fn insert_pool_operation(&self, operation: &PoolOperation) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO pool_operations 
             (transaction_signature, operation_type, timestamp, wsol_amount, usdc_amount,
              trader_address, fee_paid, compute_units_consumed, pool_address)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                operation.transaction_signature,
                operation.operation_type,
                Self::datetime_to_string(&operation.timestamp),
                operation.wsol_amount,
                operation.usdc_amount,
                operation.trader_address,
                operation.fee_paid,
                operation.compute_units_consumed,
                operation.pool_address,
            ],
        )?;
        Ok(())
    }

    pub fn get_recent_operations(&self, pool_address: &str, limit: i64) -> Result<Vec<PoolOperation>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, transaction_signature, operation_type, timestamp, wsol_amount, usdc_amount,
                    trader_address, fee_paid, compute_units_consumed, pool_address
             FROM pool_operations 
             WHERE pool_address = ? 
             ORDER BY timestamp DESC 
             LIMIT ?"
        )?;

        let mut rows = stmt.query(params![pool_address, limit])?;
        let mut operations = Vec::new();

        while let Some(row) = rows.next()? {
            let timestamp_str: String = row.get(3)?;
            
            let operation = PoolOperation {
                id: Some(row.get(0)?),
                transaction_signature: row.get(1)?,
                operation_type: row.get(2)?,
                timestamp: Self::string_to_datetime(&timestamp_str)?,
                wsol_amount: row.get(4)?,
                usdc_amount: row.get(5)?,
                trader_address: row.get(6)?,
                fee_paid: row.get(7)?,
                compute_units_consumed: row.get(8)?,
                pool_address: row.get(9)?,
            };
            operations.push(operation);
        }

        Ok(operations)
    }

    pub fn get_operations_by_type(&self, pool_address: &str, operation_type: &str) -> Result<Vec<PoolOperation>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, transaction_signature, operation_type, timestamp, wsol_amount, usdc_amount,
                    trader_address, fee_paid, compute_units_consumed, pool_address
             FROM pool_operations 
             WHERE pool_address = ? AND operation_type = ?
             ORDER BY timestamp DESC"
        )?;

        let mut rows = stmt.query(params![pool_address, operation_type])?;
        let mut operations = Vec::new();

        while let Some(row) = rows.next()? {
            let timestamp_str: String = row.get(3)?;
            
            let operation = PoolOperation {
                id: Some(row.get(0)?),
                transaction_signature: row.get(1)?,
                operation_type: row.get(2)?,
                timestamp: Self::string_to_datetime(&timestamp_str)?,
                wsol_amount: row.get(4)?,
                usdc_amount: row.get(5)?,
                trader_address: row.get(6)?,
                fee_paid: row.get(7)?,
                compute_units_consumed: row.get(8)?,
                pool_address: row.get(9)?,
            };
            operations.push(operation);
        }

        Ok(operations)
    }

    // Analytics queries
    pub fn get_daily_volume(&self, pool_address: &str, date: &str) -> Result<f64> {
        let mut stmt = self.conn.prepare(
            "SELECT COALESCE(SUM(ABS(wsol_amount)), 0) + COALESCE(SUM(ABS(usdc_amount)), 0) as total_volume
             FROM pool_operations 
             WHERE pool_address = ? AND DATE(timestamp) = ? AND operation_type = 'Swap'"
        )?;

        let volume: f64 = stmt.query_row(params![pool_address, date], |row| row.get(0))?;
        Ok(volume)
    }

    pub fn get_price_history(&self, pool_address: &str, days: i64) -> Result<Vec<(chrono::DateTime<chrono::Utc>, f64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT timestamp, wsol_usdc_price
             FROM pool_state 
             WHERE pool_address = ? AND timestamp >= datetime('now', '-' || ? || ' days')
             ORDER BY timestamp ASC"
        )?;

        let mut rows = stmt.query(params![pool_address, days.to_string()])?;
        let mut history = Vec::new();

        while let Some(row) = rows.next()? {
            let timestamp_str: String = row.get(0)?;
            let price: f64 = row.get(1)?;
            let timestamp = Self::string_to_datetime(&timestamp_str)?;
            history.push((timestamp, price));
        }

        Ok(history)
    }

    pub fn get_liquidity_changes(&self, pool_address: &str, hours: i64) -> Result<Vec<(chrono::DateTime<chrono::Utc>, f64, f64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT timestamp, total_wsol_liquidity, total_usdc_liquidity
             FROM pool_state 
             WHERE pool_address = ? AND timestamp >= datetime('now', '-' || ? || ' hours')
             ORDER BY timestamp ASC"
        )?;

        let mut rows = stmt.query(params![pool_address, hours.to_string()])?;
        let mut changes = Vec::new();

        while let Some(row) = rows.next()? {
            let timestamp_str: String = row.get(0)?;
            let wsol_liquidity: f64 = row.get(1)?;
            let usdc_liquidity: f64 = row.get(2)?;
            let timestamp = Self::string_to_datetime(&timestamp_str)?;
            changes.push((timestamp, wsol_liquidity, usdc_liquidity));
        }

        Ok(changes)
    }
} 