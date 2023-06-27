use common_structs::Epoch;

pub const MAX_PERCENTAGE: u64 = 10_000; // 100.00%
pub const DEFAULT_NUM_DECIMALS: usize = 18;
pub const DEFAULT_LOCK_EPOCHS: Epoch = 1440; // 4 years - max lock

pub static WRAPPED_FARM_TOKEN_NAME: &[u8] = b"JewelWrappedFarm";
pub static WRAPPED_FARM_TOKEN_TICKER: &[u8] = b"JWF";
pub static UNSTAKE_FARM_TOKEN_NAME: &[u8] = b"JewelUnstakeFarm";
pub static UNSTAKE_FARM_TOKEN_TICKER: &[u8] = b"JUF";
pub static JWLMEX_TOKEN_NAME: &[u8] = b"JewelMEX";
pub static JWLMEX_TOKEN_TICKER: &[u8] = b"JWLMEX";
pub static SJWLMEX_TOKEN_NAME: &[u8] = b"StakedJewelMEX";
pub static SJWLMEX_TOKEN_TICKER: &[u8] = b"SJWLMEX";

pub const FEE_COLLECTOR_COUNT: usize = 2;
pub const FEE_TREASURY_ID: usize = 0;
pub const FEE_SJWLXMEX_ID: usize = 1;
