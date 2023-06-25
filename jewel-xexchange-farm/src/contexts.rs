use common_structs::Epoch;

use crate::common::structs::FarmState;

multiversx_sc::imports!();
multiversx_sc::derive_imports!();

#[derive(TopEncode, TopDecode, NestedEncode, NestedDecode, TypeAbi, Clone)]
pub struct BaseContext<M: ManagedTypeApi> {
    pub energy_factory_address: ManagedAddress<M>,
    pub fees_collector_sc_address: ManagedAddress<M>,
    pub locked_token_wrapper_sc_address: ManagedAddress<M>,

    pub wrapped_farm_token: TokenIdentifier<M>,
    pub unstake_farm_token: TokenIdentifier<M>,
}

#[derive(TopEncode, TopDecode, NestedEncode, NestedDecode, TypeAbi, Clone, ManagedVecItem)]
pub struct FarmContext<M: ManagedTypeApi> {
    pub farm_address: ManagedAddress<M>,
    pub farm_token_id: TokenIdentifier<M>,
    pub farming_token_id: TokenIdentifier<M>,
    pub division_safety_constant: BigUint<M>,
    pub minimum_farming_epochs: Epoch,
    
    pub farm_state: FarmState<M>,
}
