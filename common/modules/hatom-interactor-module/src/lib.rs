#![no_std]
#![allow(non_snake_case)]

multiversx_sc::imports!();
multiversx_sc::derive_imports!();

type RedeemOutputType<M> = MultiValue2<EgldOrEsdtTokenPayment<M>, EsdtTokenPayment<M>>;

pub const HLS_EXCHANGE_RATE_DENOMINATOR: u64 = 1_000_000_000_000_000_000;

mod hatom_controller_proxy {
    use super::*;

    #[multiversx_sc::proxy]
    pub trait HatomControllerProxy {
        #[endpoint]
        fn enterMarkets(&self, opt_account: OptionalValue<ManagedAddress>);

        #[endpoint]
        fn exitMarket(&self, money_market: ManagedAddress, opt_tokens: OptionalValue<BigUint>) -> EsdtTokenPayment;

        #[endpoint]
        fn claimRewardsMarkets(&self, holder: &ManagedAddress, money_markets: &ManagedVec<ManagedAddress>);

        #[view]
        fn getAccountAccruedRewards(&self, supplier: &ManagedAddress, rewards_token_id: &EgldOrEsdtTokenIdentifier) -> BigUint;

        #[view]
        fn getAccountTokens(&self, money_market: &ManagedAddress, account: &ManagedAddress) -> BigUint;
    }
}

mod hatom_money_market_proxy {
    use super::*;

    #[multiversx_sc::proxy]
    pub trait HatomMoneyMarketProxy {
        #[payable("*")]
        #[endpoint]
        fn mintAndEnterMarket(&self, opt_account: OptionalValue<ManagedAddress>) -> EsdtTokenPayment;

        #[payable("*")]
        #[endpoint]
        fn mint(&self) -> EsdtTokenPayment;

        #[endpoint]
        fn borrow(&self, underlying_amount: BigUint) -> EgldOrEsdtTokenPayment;

        #[payable("*")]
        #[endpoint]
        fn repayBorrow(&self, borrower: OptionalValue<ManagedAddress>) -> EgldOrEsdtTokenPayment;

        #[payable("*")]
        #[endpoint]
        fn redeem(&self, underlying_amount: OptionalValue<BigUint>) -> RedeemOutputType<Self::Api>;

        #[view]
        fn currentTokensToUnderlyingAmount(&self, tokens: BigUint) -> BigUint;

        #[endpoint]
        fn getCurrentAccountBorrowAmount(&self, account: &ManagedAddress) -> BigUint;

        #[endpoint]
        fn getUnderlyingId(&self) -> EgldOrEsdtTokenIdentifier;

        #[endpoint]
        fn getTokenId(&self) -> TokenIdentifier;
    }
}

mod hatom_liquid_staking_proxy {
    #[multiversx_sc::proxy]
    pub trait HatomLiquidStakingProxy {
        #[view]
        fn getExchangeRate(&self) -> BigUint;
    }
}

#[multiversx_sc::module]
pub trait HatomInteractorModule
{
    #[proxy]
    fn hatom_controller_contract(&self, sc_address: ManagedAddress) -> hatom_controller_proxy::Proxy<Self::Api>;

    fn hc_enter_market(&self, hatom_controller_address: &ManagedAddress, payment_in: &EsdtTokenPayment) {
        self.hatom_controller_contract(hatom_controller_address.clone())
            .enterMarkets(OptionalValue::<ManagedAddress>::None)
            .with_esdt_transfer(payment_in.clone())
            .execute_on_dest_context()
    }

    fn hc_exit_market(&self, hatom_controller_address: &ManagedAddress, mm_address: &ManagedAddress, amount: &BigUint) -> EsdtTokenPayment {
        self.hatom_controller_contract(hatom_controller_address.clone())
            .exitMarket(mm_address.clone(), OptionalValue::Some(amount.clone()))
            .execute_on_dest_context()
    }

    fn hc_claim_rewards(
        &self,
        hatom_controller_address: &ManagedAddress,
        mm_address: &ManagedAddress,
        hatom_reward_token_ids: &ManagedVec<TokenIdentifier>,
    ) -> ManagedVec<EsdtTokenPayment> {
        let self_address = self.blockchain().get_sc_address();

        let mut old_balances = ManagedVec::<Self::Api, BigUint>::new();
        for token_id in hatom_reward_token_ids.iter() {
            old_balances.push(self.blockchain().get_esdt_balance(&self_address, &token_id, 0));
        }

        let _: IgnoreValue = self.hatom_controller_contract(hatom_controller_address.clone())
            .claimRewardsMarkets(&self_address, &ManagedVec::from_single_item(mm_address.clone()))
            .execute_on_dest_context();

        let mut payments_out = ManagedVec::new();
        let mut i = 0;
        for token_id in hatom_reward_token_ids.iter() {
            let amount = &self.blockchain().get_esdt_balance(&self_address, &token_id.clone_value(), 0) - &old_balances.get(i).clone_value();
            if amount != 0 {
                payments_out.push(EsdtTokenPayment::new(token_id.clone_value(), 0, amount));
            }
            i += 1;
        }

        payments_out
    }

    fn hc_get_rewards(
        &self,
        hatom_controller_address: &ManagedAddress,
        hatom_reward_token_ids: &ManagedVec<TokenIdentifier>
    ) -> ManagedVec<EsdtTokenPayment> {
        let self_address = self.blockchain().get_sc_address();

        let mut payments_out = ManagedVec::new();
        for token_id in hatom_reward_token_ids.iter() {
            let reward_amount: BigUint = self.hatom_controller_contract(hatom_controller_address.clone())
                .getAccountAccruedRewards(&self_address, &EgldOrEsdtTokenIdentifier::esdt(token_id.clone_value()))
                .execute_on_dest_context();
            if reward_amount != 0 {
                payments_out.push(EsdtTokenPayment::new(token_id.clone_value(), 0, reward_amount));
            }
        }

        payments_out
    }

    fn hc_get_ib_supply_amount(&self, hatom_controller_address: &ManagedAddress, mm_address: &ManagedAddress) -> BigUint {
        let self_address = self.blockchain().get_sc_address();
        self.hatom_controller_contract(hatom_controller_address.clone())
            .getAccountTokens(mm_address, &self_address)
            .execute_on_dest_context()
    }

    /////////////////////////////////////////////////////////////////////////////////////

    #[proxy]
    fn hatom_money_market_contract(&self, sc_address: ManagedAddress) -> hatom_money_market_proxy::Proxy<Self::Api>;

    fn hmm_mint_and_enter_market(&self, mm_address: &ManagedAddress, payment_in: &EsdtTokenPayment) -> EsdtTokenPayment {
        self.hatom_money_market_contract(mm_address.clone())
            .mintAndEnterMarket(OptionalValue::<ManagedAddress>::None)
            .with_esdt_transfer(payment_in.clone())
            .execute_on_dest_context()
    }

    fn hmm_mint(&self, mm_address: &ManagedAddress, payment_in: &EsdtTokenPayment) -> EsdtTokenPayment {
        self.hatom_money_market_contract(mm_address.clone())
            .mint()
            .with_esdt_transfer(payment_in.clone())
            .execute_on_dest_context()
    }

    fn hmm_borrow(&self, mm_address: &ManagedAddress, borrow_amount: &BigUint) -> EsdtTokenPayment {
        let payment_out: EgldOrEsdtTokenPayment = self.hatom_money_market_contract(mm_address.clone())
            .borrow(borrow_amount.clone())
            .execute_on_dest_context();
        payment_out.unwrap_esdt()
    }

    fn hmm_repay_borrow(&self, mm_address: &ManagedAddress, payment_in: &EsdtTokenPayment) -> EsdtTokenPayment {
        let res: EgldOrEsdtTokenPayment = self.hatom_money_market_contract(mm_address.clone())
            .repayBorrow(OptionalValue::<ManagedAddress>::None)
            .with_esdt_transfer(payment_in.clone())
            .execute_on_dest_context();

        let payment_out = res.unwrap_esdt();

        require!(
            payment_out.token_identifier == payment_in.token_identifier,
            "hmm_repay_borrow: payment_out.token_identifier is not base token"
        );
        require!(
            payment_out.amount == payment_in.amount,
            "hmm_repay_borrow: payment_out.amount != payment_in.amount"
        );

        payment_out
    }

    fn hmm_redeem(&self, mm_address: &ManagedAddress, payment_in: &EsdtTokenPayment) -> EsdtTokenPayment {
        let res: RedeemOutputType<Self::Api> = self.hatom_money_market_contract(mm_address.clone())
            .redeem(OptionalValue::<BigUint>::None)
            .with_esdt_transfer(payment_in.clone())
            .execute_on_dest_context();

        // redeem method returns base_payment_out and ib_payment_in in result (weird)
        let (base_payment_out, ib_payment_out) = res.into_tuple();
        require!(
            ib_payment_out.token_identifier == payment_in.token_identifier,
            "hmm_redeem: ib_payment_out.token_identifier is not IB token"
        );
        require!(
            ib_payment_out.amount == payment_in.amount,
            "hmm_redeem: ib_payment_out.amount != payment_in.amount"
        );
        
        base_payment_out.unwrap_esdt()
    }

    fn hmm_ib_to_base(&self, mm_address: &ManagedAddress, ib_amount: &BigUint) -> BigUint {
        self.hatom_money_market_contract(mm_address.clone())
            .currentTokensToUnderlyingAmount(ib_amount.clone())
            .execute_on_dest_context()
    }

    fn hmm_get_debt_amount(&self, mm_address: &ManagedAddress) -> BigUint {
        let self_address = self.blockchain().get_sc_address();
        self.hatom_money_market_contract(mm_address.clone())
            .getCurrentAccountBorrowAmount(&self_address)
            .execute_on_dest_context()
    }

    fn hmm_get_ib_token_id(&self, mm_address: &ManagedAddress) -> TokenIdentifier {
        self.hatom_money_market_contract(mm_address.clone())
            .getTokenId()
            .execute_on_dest_context()
    }

    /////////////////////////////////////////////////////////////////////////////////////

    #[proxy]
    fn hatom_liquid_staking_contract(&self, sc_address: ManagedAddress) -> hatom_liquid_staking_proxy::Proxy<Self::Api>;

    #[view(hlsGetExchangeRate)]
    fn hls_get_exchange_rate(&self, sc_address: &ManagedAddress) -> BigUint {
        self.hatom_liquid_staking_contract(sc_address.clone())
            .getExchangeRate()
            .execute_on_dest_context()
    }
}
