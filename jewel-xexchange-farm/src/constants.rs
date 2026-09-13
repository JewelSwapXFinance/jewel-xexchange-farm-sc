use crate::contexts::common::Epoch;

pub const MAX_PERCENTAGE: u64 = 100_000;
pub const DEFAULT_NUM_DECIMALS: usize = 18;
pub const DEFAULT_LOCK_EPOCHS: Epoch = 1440; // 4 years - max lock

pub static WRAPPED_FARM_TOKEN_NAME: &[u8] = b"JewelWrappedFarm";
pub static WRAPPED_FARM_TOKEN_TICKER: &[u8] = b"JWF";
pub static UNSTAKE_FARM_TOKEN_NAME: &[u8] = b"JewelUnstakeFarm";
pub static UNSTAKE_FARM_TOKEN_TICKER: &[u8] = b"JUF";
pub static JWLXMEX_TOKEN_NAME: &[u8] = b"JewelXMEX";
pub static JWLXMEX_TOKEN_TICKER: &[u8] = b"JWLXMEX";
pub static SJWLXMEX_TOKEN_NAME: &[u8] = b"StakedJewelXMEX";
pub static SJWLXMEX_TOKEN_TICKER: &[u8] = b"SJWLXMEX";

pub const FEE_COLLECTOR_COUNT: usize = 2;
pub const FEE_TREASURY_ID: usize = 0;
pub const FEE_SJWLXMEX_ID: usize = 1;

pub const JWLXMEX_DEFAULT_AMOUNT: u64 = 1_000_000_000_000_000_000; // 1 jwlxmex

// How many queued XMEX unlocks processPendingUnlocks takes when the caller does
// not say. One is the only size proven to matter: the full 8-entry queue reverts
// with "not enough gas" at the 600M per-tx cap.
pub const DEFAULT_PENDING_UNLOCK_BATCH: usize = 1;
