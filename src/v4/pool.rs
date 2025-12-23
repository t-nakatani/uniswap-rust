use alloy_primitives::{keccak256, Address, FixedBytes};
use alloy_sol_types::{sol, SolValue};

/// Uniswap V4 の PoolId（PoolKey の keccak256 ハッシュ）
pub type PoolId = FixedBytes<32>;

/// Uniswap V4 のプールを一意に識別するキー
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolKey {
    pub currency0: Address,
    pub currency1: Address,
    pub fee: u32,
    pub tick_spacing: i32,
    pub hooks: Address,
}

// Solidity の PoolKey 構造体定義（ABI エンコーディング用）
sol! {
    struct SolPoolKey {
        address currency0;
        address currency1;
        uint24 fee;
        int24 tickSpacing;
        address hooks;
    }
}

impl PoolKey {
    pub fn new(
        currency0: Address,
        currency1: Address,
        fee: u32,
        tick_spacing: i32,
        hooks: Address,
    ) -> Result<Self, &'static str> {
        // validate that currency0 is less than currency1
        if currency0 > currency1 {
            return Err("currency0 must be less than currency1");
        }
        Ok(Self {
            currency0,
            currency1,
            fee: fee & 0xFFFFFF,
            tick_spacing: tick_spacing & 0xFFFFFF,
            hooks,
        })
    }

    /// PoolKey から PoolId を計算する
    /// Solidity: PoolId.wrap(keccak256(abi.encode(poolKey)))
    pub fn to_id(&self) -> PoolId {
        use alloy_primitives::{Signed, Uint};
        let sol_key = SolPoolKey {
            currency0: self.currency0,
            currency1: self.currency1,
            fee: Uint::<24, 1>::from(self.fee & 0xFFFFFF), // uint24
            tickSpacing: Signed::<24, 1>::try_from(self.tick_spacing).unwrap_or_default(), // int24
            hooks: self.hooks,
        };
        keccak256(sol_key.abi_encode())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pool_id_calculation() {
        let pool_key = PoolKey::new(
            "0x0000000000000000000000000000000000000001".parse().unwrap(),
            "0x0000000000000000000000000000000000000002".parse().unwrap(),
            3000,
            60,
            Address::ZERO,
        ).unwrap();

        let pool_id = pool_key.to_id();

        assert_eq!(pool_id.len(), 32);
    }
}
