multiversx_sc::imports!();

pub struct PairContext<M: ManagedTypeApi> {
    pub pair_address: ManagedAddress<M>,
    pub farm_address: ManagedAddress<M>,
    pub first_token_id: TokenIdentifier<M>,
    pub second_token_id: TokenIdentifier<M>,
    pub first_token_reserve: BigUint<M>,
    pub second_token_reserve: BigUint<M>,
    pub lp_token_id: TokenIdentifier<M>,
    pub lp_token_supply: BigUint<M>,
    pub swap_fee: u64,
}
