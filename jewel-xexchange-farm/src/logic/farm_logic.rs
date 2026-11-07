multiversx_sc::imports!();

use crate::contexts::common::PaymentsVec;
use crate::errors::{
    ERROR_BAD_PAYMENT_TOKENS,
    ERROR_EXTERNAL_CONTRACT_OUTPUT,
    ERROR_UNBOND_TOO_SOON,
    ERROR_DISTRIBUTE_REWARD_AMOUNT,
};
use crate::common::{UnstakeFarmAttributes, WrappedFarmTokenAttributes};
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
    + crate::interactors::fee_collector_interactor::FeeCollectorInteractorModule
    + crate::interactors::locked_token_interactor::LockedTokenInteractorModule
    + crate::interactors::energy_update_interactor::EnergyUpdateInteractorModule
    + crate::interactors::jewel_swap_router_interactor::JewelSwapRouterInteractorModule
    + crate::interactors::pair_interactor::PairInteractorModule
    + crate::interactors::token_unstake_interactor::TokenUnstakeInteractorModule
    + crate::logic::locked_token_logic::LockedTokenLogicModule
    + crate::logic::zap::ZapLogicModule
{
    #[payable("*")]
    #[endpoint(enterFarm)]
    fn enter_farm_endpoint(&self, farm_address: ManagedAddress) -> ManagedVec<EsdtTokenPayment> {
        self.require_active();

        let original_payments = self.call_value().all_esdt_transfers().clone();
        
        //
        self.claim_and_update_farm_state(&farm_address);

        //
        let pair_address = self.pair_address(&farm_address).get();
        let pair_context = self.call_pair_get_context(&pair_address, &farm_address);

        // process payments
        let (mut first_amount, mut second_amount, mut lp_token_amount) = self.process_payments(
            &pair_context,
            &original_payments,
        );

        let mut payments_out = ManagedVec::new();
        // add liquidity to DEX pool and get LP token
        if first_amount != 0 || second_amount != 0 {
            // balance tokens for providing liquidity
            (first_amount, second_amount) = self.do_balance_liquidity(
                &pair_context,
                &first_amount,
                &second_amount,
            );
            
            let pair_add_liq_result = self.call_pair_add_liquidity(
                pair_address,
                EsdtTokenPayment::new(pair_context.first_token_id.clone(), 0, first_amount),
                EsdtTokenPayment::new(pair_context.second_token_id.clone(), 0, second_amount),
            );
            lp_token_amount += &pair_add_liq_result.lp_tokens.amount;

            // send remains back to the caller
            if pair_add_liq_result.first_tokens_remaining.amount > 0 {
                payments_out.push(pair_add_liq_result.first_tokens_remaining);
            }
            if pair_add_liq_result.second_tokens_remaining.amount > 0 {
                payments_out.push(pair_add_liq_result.second_tokens_remaining);
            }
        }

        //
        let mut enter_farm_payments = ManagedVec::from_single_item(
            EsdtTokenPayment::new(pair_context.lp_token_id.clone(), 0, lp_token_amount),
        );

        let old_farm_token_payment = self.farm_token_payment(&farm_address).get();
        let initial_total_farm_amount = old_farm_token_payment.amount.clone();
        if initial_total_farm_amount > 0 {
            enter_farm_payments.push(old_farm_token_payment);
        }

        let enter_farm_result = self.call_enter_farm(farm_address.clone(), enter_farm_payments);
        let (new_farm_token_payment, farm_rewards) = enter_farm_result.into_tuple();

        require!(
            new_farm_token_payment.amount > initial_total_farm_amount,
            ERROR_EXTERNAL_CONTRACT_OUTPUT
        );

        let user_farm_amount = &new_farm_token_payment.amount - &initial_total_farm_amount;
        // charge fee for protocol and XMEX stakers
        let minted_payment = self.apply_fee(farm_rewards, &farm_address);
        
        // update farm_rps
        self.update_farm_after_claim(
            &farm_address,
            new_farm_token_payment,
            minted_payment.amount,
        );

        let caller = self.blockchain().get_caller();
        let user_token_attributes = WrappedFarmTokenAttributes {
            farm_address: farm_address.clone(),
            token_rps: self.farm_rps(&farm_address).get(),
        };
        let wrapped_farm_token = self.wrapped_farm_token().nft_create(
            user_farm_amount,
            &user_token_attributes,
        );
        payments_out.push(wrapped_farm_token);

        self.send_multiple_tokens_if_not_zero(&caller, &payments_out);

        payments_out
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

        let user_rewards = self.claim_and_compute_user_rewards(&farm_address, &payment);
        
        let new_attributes = WrappedFarmTokenAttributes {
            farm_address: farm_address.clone(),
            token_rps: self.farm_rps(&farm_address).get(),
        };
        let new_farm_token = self
            .wrapped_farm_token()
            .nft_create(payment.amount, &new_attributes);
        let mut user_payments = ManagedVec::from_single_item(new_farm_token);
        if user_rewards.amount > 0 {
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

        let user_rewards = self.claim_and_compute_user_rewards(&farm_address, &payment);
        let new_farm_token_payment = self.farm_token_payment(&farm_address).get();

        self.farm_token_payment(&farm_address).set(EsdtTokenPayment::new(
            new_farm_token_payment.token_identifier.clone(),
            new_farm_token_payment.token_nonce.clone(),
            &new_farm_token_payment.amount - &payment.amount,
        ));
        self.farm_unstaked_reserve(&farm_address).update(|v| *v += &payment.amount);

        let current_epoch = self.blockchain().get_block_epoch();
        let unstake_attributes = UnstakeFarmAttributes {
            farm_address,
            unstake_epoch: current_epoch,
            token_nonce: new_farm_token_payment.token_nonce,
        };
        let unstake_token_payment = self
            .unstake_farm_token()
            .nft_create(payment.amount, &unstake_attributes);

        let mut user_payments = ManagedVec::from_single_item(unstake_token_payment);
        if user_rewards.amount > 0 {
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

        let current_epoch = self.blockchain().get_block_epoch();
        let unbond_period = self.get_minimum_farming_epochs(&farm_address);
        let unbond_epoch = token_attributes.unstake_epoch + unbond_period;
        require!(current_epoch >= unbond_epoch, ERROR_UNBOND_TOO_SOON);

        let farm_token_id = self.farm_token_payment(&farm_address).get().token_identifier;
        let unstake_payment = EsdtTokenPayment::new(
            farm_token_id.clone(),
            token_attributes.token_nonce,
            payment.amount.clone(),
        );

        // Needed in order to claim all the boosted rewards, in case they were distributed
        let empty_payment = EsdtTokenPayment::new(farm_token_id, 0u64, BigUint::zero());
        self.claim_and_compute_user_rewards(&farm_address, &empty_payment);

        let exit_farm_result = self.call_exit_farm(farm_address.clone(), unstake_payment);
        let (farming_tokens, locked_rewards_payment) = exit_farm_result.into_tuple();

        self.farm_unstaked_reserve(&farm_address).update(|v| *v -= &payment.amount);

        self.send().esdt_local_burn(
            &payment.token_identifier,
            payment.token_nonce,
            &payment.amount,
        );

        // take fee
        let user_rewards = self.apply_fee(locked_rewards_payment, &farm_address);
        
        let mut user_payments = ManagedVec::from_single_item(farming_tokens);
        if user_rewards.amount > 0 {
            user_payments.push(user_rewards);
        }
        let caller = self.blockchain().get_caller();
        self.send_multiple_tokens_if_not_zero(&caller, &user_payments);

        user_payments
    }

    // `unlock` = claimUnlocked + distributeUnlocked in one transaction, kept so the
    // existing backend cron keeps working. Since token-unstake caps
    // claimUnlockedTokens at MAX_CLAIM_UNLOCKED_TOKENS = 20 entries per call, the
    // claim alone takes most of the 600M per-tx cap for this contract, so the
    // two halves can also run as separate transactions: claimUnlocked only
    // claims and parks the MEX, distributeUnlocked swaps and distributes it.
    #[endpoint]
    fn unlock(&self) {
        self.claim_unlocked_into_pending();
        self.distribute_pending_unlocked();
    }

    #[endpoint(claimUnlocked)]
    fn claim_unlocked_endpoint(&self) -> BigUint {
        self.require_caller_has_owner_or_admin_permissions();
        self.claim_unlocked_into_pending()
    }

    #[endpoint(distributeUnlocked)]
    fn distribute_unlocked_endpoint(&self) {
        self.require_caller_has_owner_or_admin_permissions();
        self.distribute_pending_unlocked();
    }

    // Claims up to 20 matured entries from token-unstake and adds the MEX to
    // unlocked_mex_pending. Returns the MEX amount claimed by this call.
    fn claim_unlocked_into_pending(&self) -> BigUint {
        let unlock_payments = self.claim_unlocked_tokens_endpoint();

        let mex_token_id = self.mex_token_id().get();
        let mut mex_amount = BigUint::zero();
        for unlock_payment in unlock_payments {
            // token-unstake only returns base MEX; anything else is left untouched
            // rather than reverting, which would jam the queue for good
            if unlock_payment.token_identifier == mex_token_id && unlock_payment.token_nonce == 0 {
                mex_amount += unlock_payment.amount;
            }
        }

        self.unlocked_mex_pending().update(|v| *v += &mex_amount);
        mex_amount
    }

    // Swaps all parked MEX to JWLXMEX and distributes it pro-rata over
    // farm_unlock_xmex_amount / total_unlock_xmex_amount (both cumulative, as before).
    fn distribute_pending_unlocked(&self) {
        let mex_amount = self.unlocked_mex_pending().take();
        if mex_amount == 0 {
            return;
        }

        // swap to jwlxmex
        let mex_token_id = self.mex_token_id().get();
        let jwlxmex_token_id = self.jwlxmex_token().get_token_id();
        let jwlxmex_payment = self.jsr_swap(&mex_token_id, &jwlxmex_token_id, &mex_amount);

        // distribute rewards
        let total_unlock_xmex_amount = self.total_unlock_xmex_amount().get();
        let mut total_distributed_reward_amount = BigUint::zero();
        if jwlxmex_payment.amount > 0 {
            for farm_address in self.farm_addresses().iter() {
                let farm_unlock_xmex_amount = self.farm_unlock_xmex_amount(&farm_address).get();
                if farm_unlock_xmex_amount > 0 {
                    let jwlxmex_reward_amount = &jwlxmex_payment.amount * &farm_unlock_xmex_amount / &total_unlock_xmex_amount;
                    total_distributed_reward_amount = &total_distributed_reward_amount + &jwlxmex_reward_amount;

                    let minted_payment = self.distribute_fee(
                        EsdtTokenPayment::new(
                            jwlxmex_token_id.clone(),
                            0,
                            jwlxmex_reward_amount
                        )
                    );

                    self.update_farm_after_claim(
                        &farm_address,
                        self.farm_token_payment(&farm_address).get(),
                        minted_payment.amount,
                    );
                }
            }

            require!(
                jwlxmex_payment.amount >= total_distributed_reward_amount,
                ERROR_DISTRIBUTE_REWARD_AMOUNT
            );
        }
    }

    #[endpoint]
    fn compound(
        &self,
        farm_address: ManagedAddress,
    ) {
        self.require_active();

        let farm_token_id = self.farm_token_payment(&farm_address).get().token_identifier;
        let empty_payment = EsdtTokenPayment::new(farm_token_id, 0u64, BigUint::zero());
        self.claim_and_compute_user_rewards(&farm_address, &empty_payment);
    }

    #[endpoint(processPendingUnlocks)]
    fn process_pending_unlocks(&self, opt_count: OptionalValue<usize>) {
        self.require_caller_has_owner_or_admin_permissions();

        let mut pending_mapper = self.pending_unlock_payments();
        let len = pending_mapper.len();
        if len == 0 {
            return;
        }

        // Each unlock_xmex_early is an execute_on_dest_context into the energy
        // factory and is expensive enough that a whole queue does not fit under
        // the 600M per-tx cap — draining all 8 entries reverted with "not enough
        // gas". Callers pass how many to take; omitting the argument keeps the
        // already-deployed backend working and takes the safe minimum of one.
        let requested = match opt_count {
            OptionalValue::Some(count) => count,
            OptionalValue::None => DEFAULT_PENDING_UNLOCK_BATCH,
        };
        let to_process = if requested < len { requested } else { len };

        // Drain from the tail: swap_remove on the last index is a plain pop, and
        // removing each entry as it is unlocked means a successful transaction
        // always commits the progress it made instead of clearing only at the end.
        for _ in 0..to_process {
            let last = pending_mapper.len();
            let payment = pending_mapper.get(last);
            self.unlock_xmex_early(payment);
            pending_mapper.swap_remove(last);
        }
    }

    fn claim_and_compute_user_rewards(
        &self,
        farm_address: &ManagedAddress,
        payment: &EsdtTokenPayment<Self::Api>,
    ) -> EsdtTokenPayment {
        self.claim_and_update_farm_state(&farm_address);

        // The contract uses MetaESDTs for user positions, and only these need to be burned
        // Empty simulated payments are used to claim rewards and have an up-to-date farm state, for proper user position computations
        if payment.amount > 0 {
            let rewards_payment = self.compute_user_rewards_payment(
                farm_address,
                &self.get_token_attributes(&payment.token_identifier, payment.token_nonce.clone()),
                &payment.amount,
                &self.get_division_safety_constant(farm_address),
            );
            self.farm_reward_reserve(farm_address).update(|v| *v -= &rewards_payment.amount);

            self.send().esdt_local_burn(
                &payment.token_identifier,
                payment.token_nonce,
                &payment.amount,
            );

            rewards_payment
        } else {
            EsdtTokenPayment::new(
                self.jwlxmex_token().get_token_id(),
                0,
                BigUint::zero()
            )
        }
    }

    fn claim_and_update_farm_state(
        &self,
        farm_address: &ManagedAddress,
    ) {
        if self.farm_token_payment(farm_address).is_empty() {
            return;
        }
        let farm_token_payment = self.farm_token_payment(farm_address).get();
        if farm_token_payment.amount == 0 {
            return;
        }

        let (new_farm_token_payment, farm_rewards) = self.call_farm_claim(farm_address.clone(), farm_token_payment).into_tuple();

        // charge fee for protocol and XMEX stakers
        let minted_payment = self.apply_fee(farm_rewards, &farm_address);
        
        // update farm_rps
        self.update_farm_after_claim(
            farm_address,
            new_farm_token_payment,
            minted_payment.amount,
        );
    }

    fn apply_fee(&self, payment_in: EsdtTokenPayment, farm_address: &ManagedAddress) -> EsdtTokenPayment {
        if payment_in.amount == 0 {
            return EsdtTokenPayment::new(
                self.jwlxmex_token().get_token_id(),
                0,
                BigUint::zero(),
            );
        }

        // check jwlxmex price, jwlxmex < 0.2 mex
        let jwlxmex_token_id = self.jwlxmex_token().get_token_id();
        let mex_token_id = self.mex_token_id().get();
        let jwlxmex_price = self.jsr_get_amount_out(&jwlxmex_token_id, &mex_token_id, &BigUint::from(JWLXMEX_DEFAULT_AMOUNT));
        if jwlxmex_price < self.jwlxmex_min_price().get() {
            require!(
                payment_in.token_identifier == self.get_locked_token_id(),
                "Payment must be XMEX"
            );

            self.farm_unlock_xmex_amount(&farm_address).update(|v| *v += &payment_in.amount);
            self.total_unlock_xmex_amount().update(|v| *v += &payment_in.amount);

            // defer unlockEarly to a separate transaction to avoid out-of-gas
            self.pending_unlock_payments().push(&payment_in);

            return EsdtTokenPayment::new(
                self.jwlxmex_token().get_token_id(),
                0,
                BigUint::zero(),
            );
        }

        let minted_payment = self.do_mint_jwlxmex(payment_in);

        self.distribute_fee(minted_payment)
    }

    fn distribute_fee(&self, minted_payment: EsdtTokenPayment) -> EsdtTokenPayment {
        let treasury_fee_percent = self.fee_percent(FEE_TREASURY_ID).get();
        let xmex_staker_fee_percent = self.fee_percent(FEE_SJWLXMEX_ID).get();
        
        let treasury_fee = &minted_payment.amount * treasury_fee_percent / MAX_PERCENTAGE;
        let xmex_staker_fee = &minted_payment.amount * xmex_staker_fee_percent / MAX_PERCENTAGE;
        let mut user_reward_amount = &minted_payment.amount - &treasury_fee - &xmex_staker_fee;

        // treasury
        self.send_tokens_non_zero(
            &self.fee_address(FEE_TREASURY_ID).get(),
            &minted_payment.token_identifier,
            minted_payment.token_nonce,
            &treasury_fee,
        );
        // JWLXMEX/SJWLXMEX staker pool
        if self.sjwlxmex_pool_reserve().get() == 0 { // if staking pool is empty, distribute rewards to farmers
            user_reward_amount += &xmex_staker_fee;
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
        farm_address: &ManagedAddress,
        token_attributes: &WrappedFarmTokenAttributes<Self::Api>,
        token_amount: &BigUint,
        division_safety_constant: &BigUint,
    ) -> EsdtTokenPayment {
        let jwlxmex_token_id = self.jwlxmex_token().get_token_id();
        if *token_amount== 0u64 {
            return EsdtTokenPayment::new(
                jwlxmex_token_id,
                0,
                BigUint::zero(),
            );
        }
        let token_rps = token_attributes.token_rps.clone();
        let farm_rps = self.farm_rps(farm_address).get();
        let reward = if farm_rps > token_rps {
            let rps_diff = &farm_rps - &token_rps;
            token_amount * &rps_diff / division_safety_constant
        } else {
            BigUint::zero()
        };

        EsdtTokenPayment::new(jwlxmex_token_id, 0, reward)
    }

    fn require_valid_farm(&self, farm_address: &ManagedAddress) {
        require!(
            self.farm_addresses().contains(farm_address),
            "Invalid farm_address"
        );
    }

    fn update_farm_after_claim(
        &self,
        farm_address: &ManagedAddress,
        new_farm_token_payment: EsdtTokenPayment,
        farm_rewards: BigUint,
    ) {
        let farm_token_amount = new_farm_token_payment.amount.clone();
        self.farm_token_payment(farm_address).set(new_farm_token_payment);

        if farm_rewards == 0 {
            return;
        }

        let rps_increase = self.compute_farm_rps_increase(
            &farm_rewards,
            &farm_token_amount,
            &self.get_division_safety_constant(&farm_address),
        );
        self.farm_rps(farm_address).update(|v| *v += &rps_increase);
        self.farm_reward_reserve(farm_address).update(|v| *v += &farm_rewards);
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
