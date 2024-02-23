multiversx_sc::imports!();

use crate::contexts::common::PaymentsVec;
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
    + crate::interactors::farm_interactor::FarmInteractorModule
    + crate::interactors::locked_token_interactor::LockedTokenInteractorModule
    + crate::interactors::pair_interactor::PairInteractorModule
    + crate::logic::locked_token_logic::LockedTokenLogicModule
    + crate::logic::zap::ZapLogicModule
{
    #[payable("*")]
    #[endpoint(enterFarm)]
    fn enter_farm_endpoint(&self, farm_address: ManagedAddress) -> EsdtTokenPayment {
        self.require_active();

        let original_payments = self.call_value().all_esdt_transfers().clone();

        let mut farm_state_mapper = self.farm_state(&farm_address);
        require!(!farm_state_mapper.is_empty(), ERROR_FARM_DOES_NOT_EXIST);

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
            &self.get_token_attributes(&payment.token_identifier, payment.token_nonce.clone()),
            &payment.amount,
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
            &self.get_token_attributes(&payment.token_identifier, payment.token_nonce.clone()),
            &payment.amount,
            &division_safety_constant,
        );
        
        // apply fee
        let user_rewards = self.apply_fee(total_rewards);

        user_rewards
    }

    fn apply_fee(&self, payment: EsdtTokenPayment) -> EsdtTokenPayment {
        let treasury_fee_percent = self.fee_percent(FEE_TREASURY_ID).get();
        let xmex_staker_fee_percent = self.fee_percent(FEE_SJWLXMEX_ID).get();

        let minted_payment = self.do_mint_jwlxmex(payment);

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
        // JWLXMEX/SJWLXMEX staker pool
        if self.sjwlxmex_pool_reserve().get() == 0 { // if staking pool is empty
            self.send_tokens_non_zero(
                &self.fee_address(FEE_TREASURY_ID).get(),
                &minted_payment.token_identifier,
                minted_payment.token_nonce,
                &xmex_staker_fee,
            );
        } else {
            self.jwlxmex_pool_reserve().update(|v| *v += &xmex_staker_fee);
        }
        
        
        EsdtTokenPayment::new(
            minted_payment.token_identifier,
            minted_payment.token_nonce,
            user_reward_amount,
        )
    }

    fn compute_user_rewards_payment(
        &self,
        farm_state_mapper: &SingleValueMapper<FarmState<Self::Api>>,
        token_attributes: &WrappedFarmTokenAttributes<Self::Api>,
        token_amount: &BigUint,
        division_safety_constant: &BigUint,
    ) -> EsdtTokenPayment {
        let farm_state = farm_state_mapper.get();
        let locked_token_id = self.get_locked_token_id();
        if *token_amount== 0u64 {
            return EsdtTokenPayment::new(
                locked_token_id,
                farm_state.reward_token_nonce,
                BigUint::zero(),
            );
        }
        let token_rps = token_attributes.token_rps.clone();
        let reward = if farm_state.farm_rps > token_rps {
            let rps_diff = &farm_state.farm_rps - &token_rps;
            token_amount * &rps_diff / division_safety_constant
        } else {
            BigUint::zero()
        };

        EsdtTokenPayment::new(locked_token_id, farm_state.reward_token_nonce, reward)
    }

    #[endpoint]
    fn compound(
        &self,
        farm_address: ManagedAddress,
    ) -> BigUint {
        self.require_active();

        let farm_state = self.farm_state(&farm_address).get();
        let mut farm_state_mapper = self.farm_state(&farm_address);
        if farm_state.farm_staked_value == 0 {
            return BigUint::zero();
        }

        let division_safety_constant = self.get_division_safety_constant(&farm_address);
        let farm_token_id = self.get_farm_token(&farm_address);
        let current_farm_position = EsdtTokenPayment::new(
            farm_token_id,
            farm_state.farm_token_nonce,
            farm_state.farm_staked_value.clone(),
        );
        
        let claim_rewards_result =
            self.call_farm_claim(farm_address.clone(), current_farm_position);
        let (new_farm_token, farm_rewards) = claim_rewards_result.into_tuple();
        
        let opt_rewards_payment = self.update_farm_after_claim(
            &farm_state,
            &mut farm_state_mapper,
            &new_farm_token,
            farm_rewards,
            &division_safety_constant,
        );

        match opt_rewards_payment {
            Some(rewards_payment) => self.do_mint_jwlxmex(rewards_payment).amount,
            None => BigUint::zero()
        }
    }

    fn claim_and_update_farm_state(
        &self,
        farm_address: &ManagedAddress,
        farm_state_mapper: &mut SingleValueMapper<FarmState<Self::Api>>,
    ) {
        if farm_state_mapper.is_empty() {
            return;
        }
        let farm_state = farm_state_mapper.get();
        if farm_state.farm_staked_value == 0 {
            return;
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
    }

    fn update_farm_after_claim(
        &self,
        initial_farm_state: &FarmState<Self::Api>,
        farm_state_mapper: &mut SingleValueMapper<FarmState<Self::Api>>,
        new_farm_token: &EsdtTokenPayment,
        farm_rewards: EsdtTokenPayment,
        division_safety_constant: &BigUint,
    ) -> Option<EsdtTokenPayment> {
        let mut farm_state = farm_state_mapper.get();

        farm_state.farm_staked_value = new_farm_token.amount.clone();
        farm_state.farm_token_nonce = new_farm_token.token_nonce;

        if farm_rewards.amount == 0 {
            farm_state_mapper.set(farm_state);
            return None;
        }

        let rps_increase = self.compute_farm_rps_increase(
            &farm_rewards.amount,
            &new_farm_token.amount,
            division_safety_constant,
        );
        let new_rewards = if initial_farm_state.reward_reserve > 0 {
            let mut reward_payments = ManagedVec::new();
            let current_rewards = EsdtTokenPayment::new(
                farm_rewards.token_identifier.clone(),
                initial_farm_state.reward_token_nonce,
                initial_farm_state.reward_reserve.clone(),
            );
            reward_payments.push(farm_rewards);
            reward_payments.push(current_rewards);
            self.merge_locked_tokens(reward_payments)
        } else {
            farm_rewards
        };

        farm_state.reward_token_nonce = new_rewards.token_nonce.clone();
        farm_state.reward_reserve = new_rewards.amount.clone();

        farm_state.farm_rps += rps_increase;
        farm_state_mapper.set(farm_state);

        Some(new_rewards)
    }

    fn compute_farm_rps_increase(
        &self,
        reward: &BigUint,
        total_farm_amount: &BigUint,
        division_safety_constant: &BigUint,
    ) -> BigUint {
        if total_farm_amount != &0u64 {
            (reward * division_safety_constant) / total_farm_amount
        } else {
            BigUint::zero()
        }
    }
}
