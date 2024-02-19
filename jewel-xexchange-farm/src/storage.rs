use crate::common::Epoch;
use crate::common::FarmState;
use crate::common::PaymentsVec;

multiversx_sc::imports!();

#[multiversx_sc::module]
pub trait StorageModule
{
    // for read
    #[storage_mapper("farming_token_id")]
    fn farming_token_id(&self) -> SingleValueMapper<TokenIdentifier>;

    #[storage_mapper("division_safety_constant")]
    fn division_safety_constant(&self) -> SingleValueMapper<BigUint>;

    #[storage_mapper("minimum_farming_epochs")]
    fn minimum_farming_epochs(&self) -> SingleValueMapper<Epoch>;

    #[storage_mapper("lpFarmAddress")]
    fn lp_farm_address(&self) -> SingleValueMapper<ManagedAddress>;

    //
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
    #[storage_mapper("farmState")]
    fn farm_state(&self, farm_address: &ManagedAddress) -> SingleValueMapper<FarmState<Self::Api>>;

    #[storage_mapper("pair_address")]
    fn pair_address(&self, farm_address: &ManagedAddress) -> SingleValueMapper<ManagedAddress>;

    #[storage_mapper("pending_first_token_amount")]
    fn pending_first_token_amount(&self, farm_address: &ManagedAddress) -> SingleValueMapper<BigUint>;

    #[storage_mapper("pending_second_token_amount")]
    fn pending_second_token_amount(&self, farm_address: &ManagedAddress) -> SingleValueMapper<BigUint>;

    #[storage_mapper("min_deposit_base_token")]
    fn min_deposit_base_token(&self, farm_address: &ManagedAddress) -> SingleValueMapper<TokenIdentifier>;

    #[storage_mapper("min_deposit_base_amount")]
    fn min_deposit_base_amount(&self, farm_address: &ManagedAddress) -> SingleValueMapper<BigUint>;

    #[storage_mapper("farm_addresses")]
    fn farm_addresses(&self) -> UnorderedSetMapper<ManagedAddress>;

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
    #[view(getInternalLockedTokens)]
    #[storage_mapper("internalLockedTokens")]
    fn internal_locked_tokens(&self) -> SingleValueMapper<PaymentsVec<Self::Api>>;
}
