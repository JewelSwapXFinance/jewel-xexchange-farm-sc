use crate::contexts::pair_context::PairContext;

multiversx_sc::imports!();

pub const MIN_AMOUNT_OUT: u32 = 1;

pub type AddLiquidityResultType<BigUint> =
    MultiValue3<EsdtTokenPayment<BigUint>, EsdtTokenPayment<BigUint>, EsdtTokenPayment<BigUint>>;

pub type RemoveLiquidityResultType<BigUint> =
    MultiValue2<EsdtTokenPayment<BigUint>, EsdtTokenPayment<BigUint>>;

pub type SwapTokensFixedInputResultType<BigUint> = EsdtTokenPayment<BigUint>;

pub struct PairAddLiqResult<M: ManagedTypeApi> {
    pub lp_tokens: EsdtTokenPayment<M>,
    pub first_tokens_remaining: EsdtTokenPayment<M>,
    pub second_tokens_remaining: EsdtTokenPayment<M>,
}

pub struct PairRemoveLiqResult<M: ManagedTypeApi> {
    pub first_tokens: EsdtTokenPayment<M>,
    pub second_tokens: EsdtTokenPayment<M>,
}

pub type PairTokenPayments<M> = PairRemoveLiqResult<M>;

mod pair_proxy {
    use super::*;

    #[multiversx_sc::proxy]
    pub trait PairProxy {
        #[view(getReserve)]
        fn pair_reserve(&self, token_id: &TokenIdentifier) -> SingleValueMapper<BigUint>;

        #[view(getEquivalent)]
        fn get_equivalent(&self, token_in: TokenIdentifier, amount_in: BigUint) -> BigUint;

        #[payable("*")]
        #[endpoint(swapTokensFixedInput)]
        fn swap_tokens_fixed_input(
            &self,
            token_out: TokenIdentifier,
            amount_out_min: BigUint,
        ) -> SwapTokensFixedInputResultType<Self::Api>;

        #[payable("*")]
        #[endpoint(addLiquidity)]
        fn add_liquidity(
            &self,
            first_token_amount_min: BigUint,
            second_token_amount_min: BigUint,
        ) -> AddLiquidityResultType<Self::Api>;

        #[payable("*")]
        #[endpoint(removeLiquidity)]
        fn remove_liquidity(
            &self,
            first_token_amount_min: BigUint,
            second_token_amount_min: BigUint,
        ) -> RemoveLiquidityResultType<Self::Api>;
    }
}

#[multiversx_sc::module]
pub trait PairInteractorModule
{
    fn read_raw_storage_from_pair<T: TopDecode>(&self, pair_address: &ManagedAddress, key: ManagedBuffer) -> T {
        self.storage_raw()
            .read_from_address(&pair_address, key)
    }

    fn call_pair_get_first_token_id(
        &self,
        pair_address: &ManagedAddress,
    ) -> TokenIdentifier {
        self.read_raw_storage_from_pair(pair_address, ManagedBuffer::new_from_bytes(b"first_token_id"))
    }

    fn call_pair_get_second_token_id(
        &self,
        pair_address: &ManagedAddress,
    ) -> TokenIdentifier {
        self.read_raw_storage_from_pair(pair_address, ManagedBuffer::new_from_bytes(b"second_token_id"))
    }

    fn call_pair_get_total_fee_percent(
        &self,
        pair_address: &ManagedAddress,
    ) -> u64 {
        self.read_raw_storage_from_pair(pair_address, ManagedBuffer::new_from_bytes(b"total_fee_percent"))
    }

    fn call_pair_get_lp_token_id(
        &self,
        pair_address: &ManagedAddress,
    ) -> TokenIdentifier {
        self.read_raw_storage_from_pair(pair_address, ManagedBuffer::new_from_bytes(b"lpTokenIdentifier"))
    }

    fn call_pair_get_lp_token_supply(
        &self,
        pair_address: &ManagedAddress,
    ) -> BigUint {
        self.read_raw_storage_from_pair(pair_address, ManagedBuffer::new_from_bytes(b"lp_token_supply"))
    }

    fn call_pair_get_token_reserve(
        &self,
        pair_address: &ManagedAddress,
        token_id: &TokenIdentifier,
    ) -> BigUint {
        self.pair_proxy(pair_address.clone())
            .pair_reserve(token_id)
            .execute_on_dest_context()
    }

    fn call_pair_get_context(
        &self,
        pair_address: &ManagedAddress,
        farm_address: &ManagedAddress,
    ) -> PairContext<Self::Api> {
        let first_token_id = self.call_pair_get_first_token_id(pair_address);
        let second_token_id = self.call_pair_get_second_token_id(pair_address);
        PairContext {
            pair_address: pair_address.clone(),
            farm_address: farm_address.clone(),
            first_token_reserve: self.call_pair_get_token_reserve(pair_address, &first_token_id),
            second_token_reserve: self.call_pair_get_token_reserve(pair_address, &second_token_id),
            first_token_id,
            second_token_id,
            swap_fee: self.call_pair_get_total_fee_percent(pair_address),
            lp_token_id: self.call_pair_get_lp_token_id(pair_address),
            lp_token_supply: self.call_pair_get_lp_token_supply(pair_address),
        }
    }

    fn call_pair_get_equivalent(
        &self,
        pair_address: &ManagedAddress,
        token_in: &TokenIdentifier,
        amount_in: &BigUint,
        token_out: &TokenIdentifier,
    ) -> BigUint {
        if *token_in == *token_out {
            return amount_in.clone();
        }
        if *amount_in == 0 {
            return BigUint::zero();
        }

        self.pair_proxy(pair_address.clone())
            .get_equivalent(token_in.clone(), amount_in.clone())
            .execute_on_dest_context()
    }

    fn call_pair_swap(
        &self,
        pair_address: &ManagedAddress,
        token_in: &TokenIdentifier,
        amount_in: &BigUint,
        token_out: &TokenIdentifier,
    ) -> EsdtTokenPayment {
        if *amount_in == 0 {
            return EsdtTokenPayment::new(token_out.clone(), 0, BigUint::zero());
        }

        self.pair_proxy(pair_address.clone())
            .swap_tokens_fixed_input(token_out.clone(), MIN_AMOUNT_OUT)
            .with_esdt_transfer(EsdtTokenPayment::new(token_in.clone(), 0, amount_in.clone()))
            .execute_on_dest_context()
    }

    fn call_pair_add_liquidity(
        &self,
        pair_address: ManagedAddress,
        first_payment: EsdtTokenPayment,
        second_payment: EsdtTokenPayment,
    ) -> PairAddLiqResult<Self::Api> {
        let first_token_full_amount = first_payment.amount.clone();
        let second_token_full_amount = second_payment.amount.clone();
        let raw_results: AddLiquidityResultType<Self::Api> = self
            .pair_proxy(pair_address)
            .add_liquidity(MIN_AMOUNT_OUT, MIN_AMOUNT_OUT)
            .with_esdt_transfer(first_payment)
            .with_esdt_transfer(second_payment)
            .execute_on_dest_context();

        let (lp_tokens, first_tokens_used, second_tokens_used) = raw_results.into_tuple();
        let first_tokens_remaining_amount = first_token_full_amount - first_tokens_used.amount;
        let second_tokens_remaining_amount = second_token_full_amount - second_tokens_used.amount;

        let first_tokens_remaining = EsdtTokenPayment::new(
            first_tokens_used.token_identifier,
            0,
            first_tokens_remaining_amount,
        );
        let second_tokens_remaining = EsdtTokenPayment::new(
            second_tokens_used.token_identifier,
            0,
            second_tokens_remaining_amount,
        );

        PairAddLiqResult {
            lp_tokens,
            first_tokens_remaining,
            second_tokens_remaining,
        }
    }

    fn call_pair_remove_liquidity(
        &self,
        pair_address: ManagedAddress,
        lp_payment: EsdtTokenPayment,
    ) -> PairRemoveLiqResult<Self::Api> {
        let raw_results: RemoveLiquidityResultType<Self::Api> = self
            .pair_proxy(pair_address)
            .remove_liquidity(MIN_AMOUNT_OUT, MIN_AMOUNT_OUT)
            .with_esdt_transfer(lp_payment)
            .execute_on_dest_context();
        let (first_tokens, second_tokens) = raw_results.into_tuple();

        PairRemoveLiqResult {
            first_tokens,
            second_tokens,
        }
    }

    #[proxy]
    fn pair_proxy(&self, sc_address: ManagedAddress) -> pair_proxy::Proxy<Self::Api>;
}
