multiversx_sc::imports!();

use crate::contexts::common::PaymentsVec;
use crate::contexts::pair_context::PairContext;
use crate::errors::{
    ERROR_BAD_PAYMENT_TOKENS,
    ERROR_EXTERNAL_CONTRACT_OUTPUT,
    ERROR_FARM_DOES_NOT_EXIST,
    ERROR_UNBOND_TOO_SOON,
};
use crate::common::{FarmState, UnstakeFarmAttributes, WrappedFarmTokenAttributes};
use crate::constants::*;

pub type ClaimRewardsResultType<BigUint> =
    MultiValue2<EsdtTokenPayment<BigUint>, EsdtTokenPayment<BigUint>>;

#[multiversx_sc::module]
pub trait FarmLogicModule:
    permissions_module::PermissionsModule
    + state_module::StateModule
    + send_tokens_module::SendTokensModule
    + crate::utils::UtilsModule
    + crate::storage::StorageModule
    + crate::interactors::energy_query_interactor::EnergyQueryInteractorModule
    + crate::interactors::farm_interactor::FarmInteractorModule
    + crate::interactors::locked_token_interactor::LockedTokenInteractorModule
    + crate::interactors::energy_update_interactor::EnergyUpdateInteractorModule
    + crate::interactors::pair_interactor::PairInteractorModule
    + crate::logic::locked_token_logic::LockedTokenLogicModule
{
    #[payable("*")]
    #[endpoint(enterFarm)]
    fn enter_farm_endpoint(&self, farm_address: ManagedAddress) -> EsdtTokenPayment {
        self.require_active();

        let original_payments = self.call_value().all_esdt_transfers().clone();

        let mut farm_state_mapper = self.farm_state(&farm_address);
        require!(!farm_state_mapper.is_empty(), ERROR_FARM_DOES_NOT_EXIST);
        // let farming_token_id = self.get_farming_token(&farm_address);
        // require!(
        //     farming_token_id == payment.token_identifier,
        //     ERROR_BAD_PAYMENT_TOKENS
        // );

        let farm_token_id = self.get_farm_token(&farm_address);
        let division_safety_constant = self.get_division_safety_constant(&farm_address);

        // Needed in order to have the most up-to-date farm state, to properly compute the users positions
        self.claim_and_update_farm_state(&farm_address, &mut farm_state_mapper);

        //
        let pair_address = self.pair_address(&farm_address).get();
        let pair_context = self.call_pair_get_context(&pair_address, &farm_address);

        // process payments
        let (mut first_amount, mut second_amount, mut lp_token_amount) = self.process_payments(
            &pair_context,
            &original_payments,
        );

        // balance tokens for providing liquidity
        (first_amount, second_amount) = self.do_balance_liquidity(
            &pair_context,
            &(&first_amount + &self.pending_first_token_amount(&farm_address).get()),
            &(&second_amount + &self.pending_second_token_amount(&farm_address).get()),
        );

        // add liquidity to DEX pool and get LP token
        // let (received_lp_token_amount, pending_first_token_amount, pending_second_token_amount) = 
        let pair_add_liq_result = self.call_pair_add_liquidity(
            pair_address,
            EsdtTokenPayment::new(pair_context.first_token_id.clone(), 0, first_amount),
            EsdtTokenPayment::new(pair_context.second_token_id.clone(), 0, second_amount),
        );
        lp_token_amount += &pair_add_liq_result.lp_tokens.amount;
        self.pending_first_token_amount(&farm_address).set(&pair_add_liq_result.first_tokens_remaining.amount);
        self.pending_second_token_amount(&farm_address).set(&pair_add_liq_result.second_tokens_remaining.amount);

        //
        let farm_state = farm_state_mapper.get();
        let mut enter_farm_payments = ManagedVec::from_single_item(
            EsdtTokenPayment::new(pair_context.lp_token_id.clone(), 0, lp_token_amount),
        );

        let current_farm_position = EsdtTokenPayment::new(
            farm_token_id,
            farm_state.farm_token_nonce,
            farm_state.farm_staked_value.clone(),
        );
        let initial_total_farm_amount = current_farm_position.amount.clone();
        if initial_total_farm_amount > 0 {
            enter_farm_payments.push(current_farm_position);
        }

        let enter_farm_result = self.call_enter_farm(farm_address.clone(), enter_farm_payments);
        let (new_farm_token, farm_rewards) = enter_farm_result.into_tuple();

        require!(
            new_farm_token.amount > initial_total_farm_amount,
            ERROR_EXTERNAL_CONTRACT_OUTPUT
        );

        let user_farm_amount = &new_farm_token.amount - &initial_total_farm_amount;
        self.update_farm_after_claim(
            &farm_state,
            &mut farm_state_mapper,
            &new_farm_token,
            farm_rewards,
            &division_safety_constant,
        );

        let caller = self.blockchain().get_caller();
        let new_farm_state = farm_state_mapper.get();
        let user_token_attributes = WrappedFarmTokenAttributes {
            farm_address,
            token_rps: new_farm_state.farm_rps,
        };
        self.wrapped_farm_token().nft_create_and_send(
            &caller,
            user_farm_amount,
            &user_token_attributes,
        )
    }

    #[payable("*")]
    #[endpoint(claimUserRewards)]
    fn claim_user_rewards(&self) -> PaymentsVec<Self::Api> {
        self.require_active();

        let payment = self.call_value().single_esdt();
        require!(
            payment.token_identifier == self.wrapped_farm_token().get_token_id(),
            ERROR_BAD_PAYMENT_TOKENS
        );
        let token_attributes: WrappedFarmTokenAttributes<Self::Api> =
            self.get_token_attributes(&payment.token_identifier, payment.token_nonce);
        let farm_address = token_attributes.farm_address;
        
        let mut farm_state_mapper = self.farm_state(&farm_address);
        require!(!farm_state_mapper.is_empty(), ERROR_FARM_DOES_NOT_EXIST);

        let (_, user_rewards) = self
            .claim_and_compute_user_rewards(&payment, &farm_address, &mut farm_state_mapper)
            .into_tuple();
        
        let new_farm_state = farm_state_mapper.get();
        let new_attributes = WrappedFarmTokenAttributes {
            farm_address,
            token_rps: new_farm_state.farm_rps,
        };
        let new_farm_token = self
            .wrapped_farm_token()
            .nft_create(payment.amount, &new_attributes);
        let mut user_payments = ManagedVec::from_single_item(new_farm_token);
        if user_rewards.amount > 0 {
            // let wrapper_user_rewards = self.wrap_locked_token(user_rewards);
            // user_payments.push(wrapper_user_rewards);
            user_payments.push(user_rewards);
        }
        let caller = self.blockchain().get_caller();
        self.send_multiple_tokens_if_not_zero(&caller, &user_payments);

        user_payments
    }

    #[payable("*")]
    #[endpoint(unstakeFarm)]
    fn unstake_farm(&self) -> PaymentsVec<Self::Api> {
        self.require_active();

        let payment = self.call_value().single_esdt();
        require!(
            payment.token_identifier == self.wrapped_farm_token().get_token_id(),
            ERROR_BAD_PAYMENT_TOKENS
        );
        let token_attributes: WrappedFarmTokenAttributes<Self::Api> =
            self.get_token_attributes(&payment.token_identifier, payment.token_nonce);
        let farm_address = token_attributes.farm_address;

        let mut farm_state_mapper = self.farm_state(&farm_address);
        require!(!farm_state_mapper.is_empty(), ERROR_FARM_DOES_NOT_EXIST);

        let (new_farm_token, user_rewards) = self
            .claim_and_compute_user_rewards(&payment, &farm_address, &mut farm_state_mapper)
            .into_tuple();

        farm_state_mapper.update(|config| {
            config.farm_staked_value -= &payment.amount;
            config.farm_unstaked_value += &payment.amount;
        });
        let current_epoch = self.blockchain().get_block_epoch();
        let unstake_attributes = UnstakeFarmAttributes {
            farm_address,
            unstake_epoch: current_epoch,
            token_nonce: new_farm_token.token_nonce,
        };
        let unstake_token_payment = self
            .unstake_farm_token()
            .nft_create(payment.amount, &unstake_attributes);

        let mut user_payments = ManagedVec::from_single_item(unstake_token_payment);
        if user_rewards.amount > 0 {
            // let wrapper_user_rewards = self.wrap_locked_token(user_rewards);
            // user_payments.push(wrapper_user_rewards);
            user_payments.push(user_rewards);
        }
        let caller = self.blockchain().get_caller();
        self.send_multiple_tokens_if_not_zero(&caller, &user_payments);

        user_payments
    }

    #[payable("*")]
    #[endpoint(unbondFarm)]
    fn unbond_farm(&self) -> PaymentsVec<Self::Api> {
        self.require_active();

        let payment = self.call_value().single_esdt();
        require!(
            payment.token_identifier == self.unstake_farm_token().get_token_id(),
            ERROR_BAD_PAYMENT_TOKENS
        );
        let token_attributes: UnstakeFarmAttributes<Self::Api> =
            self.get_token_attributes(&payment.token_identifier, payment.token_nonce);
        let farm_address = token_attributes.farm_address;
        let mut farm_state_mapper = self.farm_state(&farm_address);
        require!(!farm_state_mapper.is_empty(), ERROR_FARM_DOES_NOT_EXIST);

        let current_epoch = self.blockchain().get_block_epoch();
        let unbond_period = self.get_minimum_farming_epochs(&farm_address);
        let unbond_epoch = token_attributes.unstake_epoch + unbond_period;
        require!(current_epoch >= unbond_epoch, ERROR_UNBOND_TOO_SOON);

        let farm_token_id = self.get_farm_token(&farm_address);
        let unstake_payment = EsdtTokenPayment::new(
            farm_token_id.clone(),
            token_attributes.token_nonce,
            payment.amount.clone(),
        );

        // Needed in order to claim all the boosted rewards, in case they were distributed
        let empty_payment = EsdtTokenPayment::new(farm_token_id, 0u64, BigUint::zero());
        self.claim_and_compute_user_rewards(&empty_payment, &farm_address, &mut farm_state_mapper);

        let exit_farm_result = self.call_exit_farm(farm_address, unstake_payment);
        let (farming_tokens, locked_rewards_payment, _) = exit_farm_result.into_tuple();

        farm_state_mapper.update(|config| {
            config.farm_unstaked_value -= &payment.amount;
        });

        self.send().esdt_local_burn(
            &payment.token_identifier,
            payment.token_nonce,
            &payment.amount,
        );

        // take fee from User's farm tokens
        let wrapped_locked_rewards_payment = self.apply_fee(locked_rewards_payment);
        
        let mut user_payments = ManagedVec::from_single_item(farming_tokens);
        if wrapped_locked_rewards_payment.amount > 0 {
            user_payments.push(wrapped_locked_rewards_payment);
        }
        let caller = self.blockchain().get_caller();
        self.send_multiple_tokens_if_not_zero(&caller, &user_payments);

        user_payments
    }

    fn claim_and_compute_user_rewards(
        &self,
        payment: &EsdtTokenPayment<Self::Api>,
        farm_address: &ManagedAddress,
        farm_state_mapper: &mut SingleValueMapper<FarmState<Self::Api>>,
    ) -> ClaimRewardsResultType<Self::Api> {
        let farm_state = farm_state_mapper.get();
        if farm_state.farm_staked_value == 0 {
            return (payment.clone(), payment.clone()).into();
        }

        let division_safety_constant = self.get_division_safety_constant(farm_address);
        let farm_token_id = self.get_farm_token(farm_address);
        let current_farm_position = EsdtTokenPayment::new(
            farm_token_id,
            farm_state.farm_token_nonce,
            farm_state.farm_staked_value.clone(),
        );
        
        let claim_rewards_result =
            self.call_farm_claim(farm_address.clone(), current_farm_position);
        let (new_farm_token, farm_rewards) = claim_rewards_result.into_tuple();
        
        self.update_farm_after_claim(
            &farm_state,
            farm_state_mapper,
            &new_farm_token,
            farm_rewards,
            &division_safety_constant,
        );

        let total_rewards = self.compute_user_rewards_payment(
            farm_state_mapper,
            payment,
            &division_safety_constant,
        );
        farm_state_mapper.update(|config| config.reward_reserve -= &total_rewards.amount);

        // The contract uses MetaESDTs for user positions, and only these need to be burned
        // Empty simulated payments are used to claim rewards and have an up-to-date farm state, for proper user position computations
        if payment.amount > 0 {
            self.send().esdt_local_burn(
                &payment.token_identifier,
                payment.token_nonce,
                &payment.amount,
            );
        }
        
        // apply fee
        let user_rewards = self.apply_fee(total_rewards);

        (new_farm_token, user_rewards).into()
    }

    fn view_claim_and_compute_user_rewards(
        &self,
        payment: &EsdtTokenPayment<Self::Api>,
        farm_address: &ManagedAddress,
        farm_state_mapper: &mut SingleValueMapper<FarmState<Self::Api>>,
    ) -> EsdtTokenPayment {
        let farm_state = farm_state_mapper.get();
        if farm_state.farm_staked_value == 0 {
            return payment.clone();
        }

        let division_safety_constant = self.get_division_safety_constant(farm_address);
        let farm_token_id = self.get_farm_token(farm_address);
        let current_farm_position = EsdtTokenPayment::new(
            farm_token_id,
            farm_state.farm_token_nonce,
            farm_state.farm_staked_value.clone(),
        );
        
        let claim_rewards_result =
            self.call_farm_claim(farm_address.clone(), current_farm_position);
        let (new_farm_token, farm_rewards) = claim_rewards_result.into_tuple();
        
        self.update_farm_after_claim(
            &farm_state,
            farm_state_mapper,
            &new_farm_token,
            farm_rewards,
            &division_safety_constant,
        );

        let total_rewards = self.compute_user_rewards_payment(
            farm_state_mapper,
            payment,
            &division_safety_constant,
        );
        
        // apply fee
        let user_rewards = self.apply_fee(total_rewards);

        user_rewards
    }

    fn apply_fee(&self, payment: EsdtTokenPayment) -> EsdtTokenPayment {
        let treasury_fee_percent = self.fee_percent(FEE_TREASURY_ID).get();
        let xmex_staker_fee_percent = self.fee_percent(FEE_SJWLXMEX_ID).get();

        let minted_payment = self.do_mint_jwlmex(payment);

        let treasury_fee = &minted_payment.amount * treasury_fee_percent / MAX_PERCENTAGE;
        let xmex_staker_fee = &minted_payment.amount * xmex_staker_fee_percent / MAX_PERCENTAGE;
        let user_reward_amount = &minted_payment.amount - &treasury_fee - &xmex_staker_fee;
        // treasury
        self.send_tokens_non_zero(
            &self.fee_address(FEE_TREASURY_ID).get(),
            &minted_payment.token_identifier,
            minted_payment.token_nonce,
            &treasury_fee,
        );
        // JWLXMEX/SJWLMEX staker pool
        self.jwlmex_pool_reserve().update(|v| *v += &xmex_staker_fee);
        
        EsdtTokenPayment::new(
            minted_payment.token_identifier,
            minted_payment.token_nonce,
            user_reward_amount,
        )
    }

    fn compute_user_rewards_payment(
        &self,
        farm_state_mapper: &mut SingleValueMapper<FarmState<Self::Api>>,
        payment: &EsdtTokenPayment,
        division_safety_constant: &BigUint,
    ) -> EsdtTokenPayment {
        let farm_state = farm_state_mapper.get();
        let locked_token_id = self.get_locked_token_id();
        if payment.amount == 0u64 {
            return EsdtTokenPayment::new(
                locked_token_id,
                farm_state.reward_token_nonce,
                BigUint::zero(),
            );
        }
        let token_attributes: WrappedFarmTokenAttributes<Self::Api> =
            self.get_token_attributes(&payment.token_identifier, payment.token_nonce);
        let token_rps = token_attributes.token_rps;
        let reward = if farm_state.farm_rps > token_rps {
            let rps_diff = &farm_state.farm_rps - &token_rps;
            &payment.amount * &rps_diff / division_safety_constant
        } else {
            BigUint::zero()
        };

        EsdtTokenPayment::new(locked_token_id, farm_state.reward_token_nonce, reward)
    }

    //
    fn find_token_amount_in_payments(
        &self,
        target_token: &TokenIdentifier,
        payments: &ManagedVec<EsdtTokenPayment>
    ) -> BigUint {
        let opt_payment = payments
            .iter()
            .find(|payment| payment.token_identifier == *target_token);

        match opt_payment {
            Some(payment) => payment.amount,
            None => BigUint::zero(),
        }
    }

    /// return (swap_amount, is_reversed)
    fn calc_optimal_deposit(
        &self,
        amount_a: &BigUint,
        amount_b: &BigUint,
        reserve_a: &BigUint,
        reserve_b: &BigUint,
        swap_fee_percent: u64,
    ) -> (BigUint, bool) {
        if amount_a * reserve_b >= amount_b * reserve_a {
            (self.calc_optimal_deposit_a(amount_a, amount_b, reserve_a, reserve_b, swap_fee_percent), false)
        } else {
            (self.calc_optimal_deposit_a(amount_b, amount_a, reserve_b, reserve_a, swap_fee_percent), true)
        }
    }

    /// amount_a amount of token A desired to deposit
    /// amount_b amonut of token B desired to deposit
    /// reserve_a amount of token A in reserve
    /// reserve_b amount of token B in reserve
    fn calc_optimal_deposit_a(
        &self,
        amount_a: &BigUint,
        amount_b: &BigUint,
        reserve_a: &BigUint,
        reserve_b: &BigUint,
        swap_fee_percent: u64,
    ) -> BigUint {
        require!(
            amount_a * reserve_b >= amount_b * reserve_a,
            "calc_optimal_deposit_a: Reversed"
        );

        let a = MAX_PERCENTAGE - swap_fee_percent;
        let b = reserve_a * (MAX_PERCENTAGE * 2 - swap_fee_percent);
        let _c = &(amount_a * reserve_b) - &(amount_b * reserve_a);
        let c = &_c * MAX_PERCENTAGE / &(amount_b + reserve_b) * reserve_a;

        let d = &c * a * 4u64;
        let e = (&(&b * &b) + &d).sqrt();

        let numerator = &e - &b;
        let denominator = a * 2u64;

        &numerator / denominator
    }

    fn get_equivalent(
        &self,
        pair_context: &PairContext<Self::Api>,
        token_in: &TokenIdentifier,
        token_out: &TokenIdentifier,
        amount_in: &BigUint,
    ) -> BigUint {
        if *token_in == pair_context.lp_token_id {    // if token_in is LP token
            let first_amount = &pair_context.first_token_reserve * amount_in / &pair_context.lp_token_supply;
            let second_amount = &pair_context.second_token_reserve * amount_in / &pair_context.lp_token_supply;
            
            &self.call_pair_get_equivalent(
                &pair_context.pair_address,
                &pair_context.first_token_id,
                &first_amount,
                token_out,
            ) + &self.call_pair_get_equivalent(
                &pair_context.pair_address,
                &pair_context.second_token_id,
                &second_amount,
                token_out,
            )
        } else {
            self.call_pair_get_equivalent(
                &pair_context.pair_address,
                token_in,
                amount_in,
                token_out,
            )
        }
    }

    fn process_payments(
        &self,
        pair_context: &PairContext<Self::Api>,
        payments: &ManagedVec<EsdtTokenPayment>,
    ) -> (BigUint, BigUint, BigUint) {
        // check token is valid
        for payment in payments.iter() {
            require!(
                payment.token_identifier == pair_context.first_token_id || payment.token_identifier == pair_context.second_token_id || payment.token_identifier == pair_context.lp_token_id,
                "Wrong payment token"
            );
        }

        let first_amount = self.find_token_amount_in_payments(&pair_context.first_token_id, &payments);
        let second_amount = self.find_token_amount_in_payments(&pair_context.second_token_id, &payments);
        let lp_amount = self.find_token_amount_in_payments(&pair_context.lp_token_id, &payments);
        let min_deposit_base_token = self.min_deposit_base_token(&pair_context.farm_address).get();
        let min_deposit_base_amount = self.min_deposit_base_amount(&pair_context.farm_address).get();

        // check min_deposit_value
        let value_sum_in_mdbt
            = &self.get_equivalent(&pair_context, &pair_context.first_token_id, &min_deposit_base_token, &first_amount)
                + &self.get_equivalent(&pair_context, &pair_context.second_token_id, &min_deposit_base_token, &second_amount)
                + &self.get_equivalent(&pair_context, &pair_context.lp_token_id, &min_deposit_base_token, &lp_amount);
        require!(
            value_sum_in_mdbt >= min_deposit_base_amount,
            "Total value of deposit tokens must be greater than minimum deposit value"
        );

        (first_amount, second_amount, lp_amount)
    }

    fn do_balance_liquidity(
        &self,
        pair_context: &PairContext<Self::Api>,
        old_first_amount: &BigUint,
        old_second_amount: &BigUint,
    ) -> (BigUint, BigUint) {
        // balance liquidty
        let (swap_amount_in, is_reversed) = self.calc_optimal_deposit(
            old_first_amount,
            old_second_amount,
            &pair_context.first_token_reserve,
            &pair_context.second_token_reserve,
            pair_context.swap_fee.clone(),
        );

        let (new_first_amount, new_second_amount) = if !is_reversed {
            let swap_payment_out = self.call_pair_swap(
                &pair_context.pair_address,
                &pair_context.first_token_id,
                &swap_amount_in,
                &pair_context.second_token_id,
            );
            (old_first_amount - &swap_amount_in, old_second_amount + &swap_payment_out.amount)
        } else {
            let swap_payment_out = self.call_pair_swap(
                &pair_context.pair_address,
                &pair_context.second_token_id,
                &swap_amount_in,
                &pair_context.first_token_id,
            );
            (old_first_amount + &swap_payment_out.amount, old_second_amount - &swap_amount_in)
        };

        (new_first_amount, new_second_amount)
    }
}
