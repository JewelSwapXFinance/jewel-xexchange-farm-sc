multiversx_sc::imports!();

#[multiversx_sc::module]
pub trait StorageModule
{
    #[storage_mapper("energy_update_sc_address")]
    fn energy_update_sc_address(&self) -> SingleValueMapper<ManagedAddress>;
    
    #[storage_mapper("energy_factory_address")]
    fn energy_factory_address(&self) -> SingleValueMapper<ManagedAddress>;

    #[storage_mapper("feesCollectorScAddress")]
    fn fees_collector_sc_address(&self) -> SingleValueMapper<ManagedAddress>;

    #[storage_mapper("lockedTokenWrapperScAddress")]
    fn locked_token_wrapper_sc_address(&self) -> SingleValueMapper<ManagedAddress>;

    // storages
    #[storage_mapper("wrappedFarmTokenId")]
    fn wrapped_farm_token(&self) -> NonFungibleTokenMapper;

    #[storage_mapper("unstakeFarmTokenId")]
    fn unstake_farm_token(&self) -> NonFungibleTokenMapper;

    #[storage_mapper("jwlxmex_token")]
    fn jwlxmex_token(&self) -> FungibleTokenMapper;

    #[storage_mapper("sjwlxmex_token")]
    fn sjwlxmex_token(&self) -> FungibleTokenMapper;

    //
    #[storage_mapper("fee_percent")]
    fn fee_percent(&self, id: usize) -> SingleValueMapper<u64>;

    #[storage_mapper("fee_address")]
    fn fee_address(&self, id: usize) -> SingleValueMapper<ManagedAddress>;

    //
    #[storage_mapper("farm_addresses")]
    fn farm_addresses(&self) -> UnorderedSetMapper<ManagedAddress>;

    #[storage_mapper("min_deposit_base_token")]
    fn min_deposit_base_token(&self, farm_address: &ManagedAddress) -> SingleValueMapper<TokenIdentifier>;

    #[storage_mapper("min_deposit_base_amount")]
    fn min_deposit_base_amount(&self, farm_address: &ManagedAddress) -> SingleValueMapper<BigUint>;

    #[storage_mapper("farm_token_payment")]
    fn farm_token_payment(&self, farm_address: &ManagedAddress) -> SingleValueMapper<EsdtTokenPayment>;

    #[storage_mapper("farm_unstaked_reserve")]
    fn farm_unstaked_reserve(&self, farm_address: &ManagedAddress) -> SingleValueMapper<BigUint>;

    #[storage_mapper("farm_reward_reserve")]
    fn farm_reward_reserve(&self, farm_address: &ManagedAddress) -> SingleValueMapper<BigUint>;

    #[storage_mapper("farm_rps")]
    fn farm_rps(&self, farm_address: &ManagedAddress) -> SingleValueMapper<BigUint>;

    //
    #[storage_mapper("pair_address")]
    fn pair_address(&self, farm_address: &ManagedAddress) -> SingleValueMapper<ManagedAddress>;

    //
    #[storage_mapper("farm_unlock_xmex_amount")]
    fn farm_unlock_xmex_amount(&self, farm_address: &ManagedAddress) -> SingleValueMapper<BigUint>;

    //
    #[storage_mapper("locked_xmex_reserve")]
    fn locked_xmex_reserve(&self) -> SingleValueMapper<BigUint>;

    #[storage_mapper("jwlxmex_supply")]
    fn jwlxmex_supply(&self) -> SingleValueMapper<BigUint>;

    //
    #[storage_mapper("jwlxmex_pool_reserve")]
    fn jwlxmex_pool_reserve(&self) -> SingleValueMapper<BigUint>;

    #[storage_mapper("sjwlxmex_pool_reserve")]
    fn sjwlxmex_pool_reserve(&self) -> SingleValueMapper<BigUint>;

    //
    #[storage_mapper("internal_locked_token")]
    fn internal_locked_token(&self) -> SingleValueMapper<EsdtTokenPayment>;

    //
    #[storage_mapper("jewel_swap_router_address")]
    fn jewel_swap_router_address(&self) -> SingleValueMapper<ManagedAddress>;

    //
    #[storage_mapper("mex_token_id")]
    fn mex_token_id(&self) -> SingleValueMapper<TokenIdentifier>;
    
    #[storage_mapper("wegld_token_id")]
    fn wegld_token_id(&self) -> SingleValueMapper<TokenIdentifier>;

    #[view(getRewards)]
    #[storage_mapper("rewards")]
    fn rewards(&self) -> VecMapper<EsdtTokenPayment>;

    //
    #[storage_mapper("token_unstake_sc_address")]
    fn token_unstake_sc_address(&self) -> SingleValueMapper<ManagedAddress>;

    #[storage_mapper("jwlxmex_min_price")]
    fn jwlxmex_min_price(&self) -> SingleValueMapper<BigUint>; // 1 jwlxmex : 0.2 mex

    #[storage_mapper("total_unlock_xmex_amount")]
    fn total_unlock_xmex_amount(&self) -> SingleValueMapper<BigUint>;

    #[storage_mapper("unlockable_xmex_token_nonces")]
    fn unlockable_xmex_token_nonces(&self) -> UnorderedSetMapper<u64>;

    #[storage_mapper("unlockable_xmex_token_amount")]
    fn unlockable_xmex_token_amount(&self, token_nonce: u64) -> SingleValueMapper<BigUint>;

    #[storage_mapper("claim_fees_collector_unlock_xmex_amount")]
    fn claim_fees_collector_unlock_xmex_amount(&self) -> SingleValueMapper<BigUint>;

    #[storage_mapper("claim_fees_collector_unlocked_mex_amount")]
    fn claim_fees_collector_unlocked_mex_amount(&self) -> SingleValueMapper<BigUint>;
}
