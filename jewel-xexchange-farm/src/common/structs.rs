multiversx_sc::imports!();
multiversx_sc::derive_imports!();

use common_structs::{Epoch, Nonce};

#[derive(TopEncode, TopDecode, NestedEncode, NestedDecode, TypeAbi, Clone, ManagedVecItem)]
pub struct FarmState<M: ManagedTypeApi> {
    pub farm_staked_value: BigUint<M>,
    pub farm_token_nonce: Nonce,
    pub reward_token_nonce: Nonce,
    pub farm_unstaked_value: BigUint<M>,
    pub reward_reserve: BigUint<M>,
    pub farm_rps: BigUint<M>,
}

#[derive(TypeAbi, TopEncode, TopDecode, Debug, PartialEq)]
pub struct WrappedFarmTokenAttributes<M: ManagedTypeApi> {
    pub farm_address: ManagedAddress<M>,
    pub token_rps: BigUint<M>,
}

#[derive(TypeAbi, TopEncode, TopDecode, Debug, PartialEq)]
pub struct UnstakeFarmAttributes<M: ManagedTypeApi> {
    pub farm_address: ManagedAddress<M>,
    pub unstake_epoch: Epoch,
    pub token_nonce: Nonce,
}
