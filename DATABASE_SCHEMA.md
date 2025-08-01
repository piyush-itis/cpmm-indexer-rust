# Database Schema Documentation

## Overview
This document describes the database schema for storing Raydium CPMM pool state and operations data.

## Database: `raydium_pool.db` (SQLite)

### Table 1: `pool_state`
Stores the current state of the WSOL-USDC pool.

| Column | Type | Description | Constraints |
|--------|------|-------------|-------------|
| `id` | INTEGER | Primary key | PRIMARY KEY, AUTOINCREMENT |
| `timestamp` | TEXT | When this state was recorded | NOT NULL |
| `wsol_usdc_price` | REAL | Current WSOL/USDC price | NOT NULL |
| `total_wsol_liquidity` | REAL | Total WSOL liquidity in pool | NOT NULL |
| `total_usdc_liquidity` | REAL | Total USDC liquidity in pool | NOT NULL |
| `wsol_mint_address` | TEXT | WSOL token mint address | NOT NULL |
| `usdc_mint_address` | TEXT | USDC token mint address | NOT NULL |
| `pool_address` | TEXT | Pool contract address | NOT NULL, UNIQUE |
| `last_update` | TEXT | Last update timestamp | NOT NULL |

**Indexes:**
- Primary key on `id`
- Unique constraint on `pool_address`

### Table 2: `pool_operations`
Stores individual pool operations (swaps, liquidity changes, etc.).

| Column | Type | Description | Constraints |
|--------|------|-------------|-------------|
| `id` | INTEGER | Primary key | PRIMARY KEY, AUTOINCREMENT |
| `transaction_signature` | TEXT | Solana transaction signature | NOT NULL, UNIQUE |
| `operation_type` | TEXT | Type of operation (Swap, AddLiquidity, etc.) | NOT NULL |
| `timestamp` | TEXT | When operation occurred | NOT NULL |
| `wsol_amount` | REAL | WSOL amount involved | NULL |
| `usdc_amount` | REAL | USDC amount involved | NULL |
| `trader_address` | TEXT | Address of trader/liquidity provider | NULL |
| `fee_paid` | REAL | Transaction fee paid | NULL |
| `compute_units_consumed` | INTEGER | Compute units consumed | NULL |
| `pool_address` | TEXT | Pool contract address | NOT NULL |
| `created_at` | TEXT | Record creation timestamp | DEFAULT (datetime('now')) |

**Indexes:**
- Primary key on `id`
- Unique constraint on `transaction_signature`
- Index on `timestamp` for time-based queries
- Index on `operation_type` for filtering by operation type
- Index on `pool_address` for pool-specific queries

## Key Features

### 1. **Pool State Management**
- Single row per pool (UPSERT pattern)
- Tracks current price and liquidity
- Maintains token mint addresses
- Timestamps for state changes

### 2. **Operation History**
- Complete transaction history
- Detailed operation metadata
- Token amount tracking
- Fee and compute unit monitoring

### 3. **Analytics Support**
- Time-based queries for price history
- Volume calculations
- Liquidity change tracking
- Operation type filtering

### 4. **Data Integrity**
- Unique constraints prevent duplicates
- Proper indexing for performance
- Timestamp tracking for all records
- Foreign key relationships (logical)

## Sample Queries

### Get Current Pool State
```sql
SELECT * FROM pool_state WHERE pool_address = 'HhRA2S8LrDFi8cWNXhCSXre31RgLkTFMj7bM1FK99CaZ';
```

### Get Recent Operations
```sql
SELECT * FROM pool_operations 
WHERE pool_address = 'HhRA2S8LrDFi8cWNXhCSXre31RgLkTFMj7bM1FK99CaZ'
ORDER BY timestamp DESC 
LIMIT 10;
```

### Get Daily Volume
```sql
SELECT COALESCE(SUM(ABS(wsol_amount)), 0) + COALESCE(SUM(ABS(usdc_amount)), 0) as total_volume
FROM pool_operations 
WHERE pool_address = 'HhRA2S8LrDFi8cWNXhCSXre31RgLkTFMj7bM1FK99CaZ' 
  AND DATE(timestamp) = '2024-01-15' 
  AND operation_type = 'Swap';
```

### Get Price History
```sql
SELECT timestamp, wsol_usdc_price
FROM pool_state 
WHERE pool_address = 'HhRA2S8LrDFi8cWNXhCSXre31RgLkTFMj7bM1FK99CaZ'
  AND timestamp >= datetime('now', '-7 days')
ORDER BY timestamp ASC;
```

## Token Addresses

- **WSOL Mint**: `So11111111111111111111111111111111111111112`
- **USDC Mint**: `EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v`
- **WSOL-USDC Pool**: `HhRA2S8LrDFi8cWNXhCSXre31RgLkTFMj7bM1FK99CaZ`

## Implementation Notes

1. **DateTime Storage**: All timestamps are stored as RFC3339 strings for SQLite compatibility
2. **Token Amounts**: Stored as REAL values, converted from raw Solana units (1e9)
3. **Error Handling**: Comprehensive error handling with proper Result types
4. **Performance**: Indexed for efficient querying of common operations
5. **Scalability**: Designed to handle high-frequency updates and large datasets

## Future Enhancements

1. **Partitioning**: Consider table partitioning for large datasets
2. **Compression**: Implement data compression for historical data
3. **Backup**: Automated backup and recovery procedures
4. **Monitoring**: Database performance monitoring and alerting
5. **API**: REST API for external data access 