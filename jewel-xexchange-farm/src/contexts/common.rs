use super::locked_token_types::{UnlockSchedule, LockedAssetTokenAttributesEx, LockedAssetTokenAttributes};

multiversx_sc::imports!();
multiversx_sc::derive_imports!();

pub type Nonce = u64;
pub type Epoch = u64;
pub type Week = usize;
pub type Percent = u64;
pub type PaymentsVec<M> = ManagedVec<M, EsdtTokenPayment<M>>;
pub type UnlockPeriod<M> = UnlockSchedule<M>;
pub type OldLockedTokenAttributes<M> = LockedAssetTokenAttributesEx<M>;
pub type InitialOldLockedTokenAttributes<M> = LockedAssetTokenAttributes<M>;

#[derive(TypeAbi, TopEncode, TopDecode, NestedDecode, NestedEncode, Debug, PartialEq, ManagedVecItem)]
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

#[derive(TopEncode, TopDecode, NestedEncode, NestedDecode, TypeAbi, Clone)]
pub struct BaseContext<M: ManagedTypeApi> {
    pub energy_update_sc_address: ManagedAddress<M>,
    pub energy_factory_address: ManagedAddress<M>,
    pub fees_collector_sc_address: ManagedAddress<M>,
    pub locked_token_wrapper_sc_address: ManagedAddress<M>,

    pub wrapped_farm_token: TokenIdentifier<M>,
    pub unstake_farm_token: TokenIdentifier<M>,
    pub jwlxmex_token: TokenIdentifier<M>,
    pub sjwlxmex_token: TokenIdentifier<M>,

    pub fee_percents: ManagedVec<M, u64>,
    pub fee_addresses: ManagedVec<M, ManagedAddress<M>>,
}

#[derive(TopEncode, TopDecode, NestedEncode, NestedDecode, TypeAbi, Clone)]
pub struct StatsContext<M: ManagedTypeApi> {
    pub locked_xmex_reserve: BigUint<M>,
    pub jwlxmex_supply: BigUint<M>,
    pub jwlxmex_pool_reserve: BigUint<M>,
    pub sjwlxmex_pool_reserve: BigUint<M>,
    pub internal_locked_token: EsdtTokenPayment<M>,
}

#[derive(TopEncode, TopDecode, NestedEncode, NestedDecode, TypeAbi, Clone, ManagedVecItem)]
pub struct FarmContext<M: ManagedTypeApi> {
    pub farm_address: ManagedAddress<M>,
    pub farm_token_id: TokenIdentifier<M>,
    pub farming_token_id: TokenIdentifier<M>,
    pub division_safety_constant: BigUint<M>,
    pub minimum_farming_epochs: Epoch,
    
    pub farm_token_payment: EsdtTokenPayment<M>,
    pub farm_unstaked_reserve: BigUint<M>,
    pub farm_reward_reserve: BigUint<M>,
    pub farm_rps: BigUint<M>,

    pub pair_address: ManagedAddress<M>,
    pub pair_token_ids: ManagedVec<M, TokenIdentifier<M>>,
    pub pair_token_amounts: ManagedVec<M, BigUint<M>>,

    pub min_deposit_base_token: TokenIdentifier<M>,
    pub min_deposit_base_amount: BigUint<M>,
}

#[derive(TopEncode, TopDecode, NestedEncode, NestedDecode, TypeAbi, Clone, ManagedVecItem)]
pub struct FarmTokenContext<M: ManagedTypeApi> {
    pub user_reward_amounts_vec: ManagedVec<M, BigUint<M>>,
    pub pair_token_payments_vec: ManagedVec<M, ManagedVec<M, EsdtTokenPayment<M>>>,
}

#[derive(
    ManagedVecItem,
    TopEncode,
    TopDecode,
    NestedEncode,
    NestedDecode,
    TypeAbi,
    Clone,
    PartialEq,
    Debug,
)]
pub struct FarmTokenAttributes<M: ManagedTypeApi> {
    pub reward_per_share: BigUint<M>,
    pub entering_epoch: Epoch,
    pub compounded_reward: BigUint<M>,
    pub current_farm_amount: BigUint<M>,
    pub original_owner: ManagedAddress<M>,
}

#[derive(TopEncode, TopDecode, NestedEncode, NestedDecode, TypeAbi, Clone, ManagedVecItem)]
pub struct UnlockableXmexContext<M: ManagedTypeApi> {
    pub token_nonce: u64,
    pub token_amount: BigUint<M>,
}
