use crate::constants::{DEFAULT_LOCK_EPOCHS, FEE_TREASURY_ID, MAX_PERCENTAGE};
use crate::errors::{ERROR_BAD_PAYMENT_TOKENS, ERROR_LOCKED_TOKENS_NOT_FOUND};

multiversx_sc::imports!();

use crate::constants::*;

#[multiversx_sc::module]
pub trait LockedTokenLogicModule:
    permissions_module::PermissionsModule
    + state_module::StateModule
    + send_tokens_module::SendTokensModule
    + crate::storage::StorageModule
    + crate::utils::UtilsModule
    + crate::interactors::locked_token_interactor::LockedTokenInteractorModule
    + crate::interactors::energy_update_interactor::EnergyUpdateInteractorModule
    + crate::interactors::fee_collector_interactor::FeeCollectorInteractorModule
    + crate::interactors::jewel_swap_router_interactor::JewelSwapRouterInteractorModule
{
    #[endpoint(claimFeesCollectorRewards)]
    fn claim_fees_collector_rewards(&self) {
        self.require_active();

        let mut rewards = self.call_fees_collector_claim();
        let rewards_len = rewards.len();
        if rewards_len == 0 {
            return;
        }

        let locked_token_id = self.get_locked_token_id();
        // locked token rewards, if any, are always in the last position
        let last_payment = rewards.get(rewards_len - 1);
        if last_payment.token_identifier == locked_token_id {
            // check jwlxmex price, jwlxmex < 0.2 mex
            let jwlxmex_token_id = self.jwlxmex_token().get_token_id();
            let mex_token_id = self.mex_token_id().get();
            let jwlxmex_price = self.jsr_get_amount_out(&jwlxmex_token_id, &mex_token_id, &BigUint::from(JWLXMEX_DEFAULT_AMOUNT));
            if jwlxmex_price < self.jwlxmex_min_price().get() {
                self.total_unlock_xmex_amount().update(|v| *v += &last_payment.amount);
                self.claim_fees_collector_unlock_xmex_amount().update(|v| *v += &last_payment.amount);
                rewards.remove(rewards_len - 1);

                self.do_save_unlockable_xmex_token(last_payment);
            } else {
                // old logic
                let jwlxmex_payment = self.do_mint_jwlxmex(last_payment);
                rewards.remove(rewards_len - 1);
                rewards.push(jwlxmex_payment);
            }
        }

        let mut rewards_mapper = self.rewards();
        for reward in rewards.iter() {
            rewards_mapper.push(&reward);
        }
    }

    #[endpoint(distributeRewards)]
    fn distribute_rewards(&self, count: usize) {
        self.require_active();

        // extract a given number of reward payments from rewards VecMapper
        let mut rewards_mapper = self.rewards();
        let n = rewards_mapper.len();
        require!(
            n > 0,
            "[distribute_rewards] empty rewards"
        );
        let mut rewards: ManagedVec<EsdtTokenPayment> = ManagedVec::new();
        for i in 0..count {
            if i >= n {
                break;
            }

            // pop from the last item
            let index = n - i;
            let reward = rewards_mapper.get(index);
            rewards_mapper.swap_remove(index);
            rewards.push(reward);
        }

        // swap all swappable coins to JWLXMEX
        // and gather non-swappable coins
        let jwlxmex_token_id = self.jwlxmex_token().get_token_id();
        let wegld_token_id = self.wegld_token_id().get();
        let mex_token_id = self.mex_token_id().get();
        let mut jwlxmex_amount = BigUint::zero();
        let mut wegld_amount = BigUint::zero();
        let mut mex_amount = BigUint::zero();
        let mut remain_payments = ManagedVec::new();
        for payment in rewards.iter() {
            if self.jsr_is_valid_swap_route(&payment.token_identifier, &wegld_token_id) {
                let payment_out = self.jsr_swap(
                    &payment.token_identifier,
                    &wegld_token_id,
                    &payment.amount
                );
                wegld_amount += &payment_out.amount;
            } else if self.jsr_is_valid_swap_route(&payment.token_identifier, &mex_token_id) {
                let payment_out = self.jsr_swap(
                    &payment.token_identifier,
                    &mex_token_id,
                    &payment.amount
                );
                mex_amount += &payment_out.amount;
            } else if self.jsr_is_valid_swap_route(&payment.token_identifier, &jwlxmex_token_id) {
                let payment_out = self.jsr_swap(
                    &payment.token_identifier,
                    &jwlxmex_token_id,
                    &payment.amount
                );
                jwlxmex_amount += &payment_out.amount;
            } else {
                remain_payments.push(payment);
            }
        }
        if wegld_amount > 0 {
            let payment_out = self.jsr_swap(
                &wegld_token_id,
                &mex_token_id,
                &wegld_amount
            );
            mex_amount += &payment_out.amount;
        }
        if mex_amount > 0 {
            let payment_out = self.jsr_swap(
                &mex_token_id,
                &jwlxmex_token_id,
                &mex_amount
            );
            jwlxmex_amount += &payment_out.amount;
        }


        let claim_fees_collector_jwlxmex_amount = self.claim_fees_collector_jwlxmex_amount().get();
        if claim_fees_collector_jwlxmex_amount > 0 {
            jwlxmex_amount += &claim_fees_collector_jwlxmex_amount;
            self.claim_fees_collector_jwlxmex_amount().set(BigUint::zero());
        }

        // if there is JWLXMEX rewards
        if jwlxmex_amount > 0 {
            // compute distribution amounts
            let compounding_amount = &jwlxmex_amount * 70_000u64 / MAX_PERCENTAGE;
            let stakers_amount = &jwlxmex_amount * 15_000u64 / MAX_PERCENTAGE;
            let mut treasury_amount = &jwlxmex_amount - &compounding_amount - &stakers_amount;

            // compound
            // TODO
            treasury_amount += compounding_amount;

            // for stakers
            self.jwlxmex_pool_reserve().update(|v| *v += &stakers_amount);

            // treasury
            // add payment to remain_payments vec which will be sent to Treasury
            remain_payments.push(EsdtTokenPayment::new(jwlxmex_token_id, 0, treasury_amount));
        }

        // send non-swappable coins to Treasury
        self.send_multiple_tokens_if_not_zero(
            &self.fee_address(FEE_TREASURY_ID).get(),
            &remain_payments
        );
    }

    /// Endpoint that can extend the locking period of all the locked tokens to a specific epoch
    #[endpoint(extendLockPeriod)]
    fn extend_lock_period(&self) {
        self.require_active();
        require!(
            !self.internal_locked_token().is_empty(),
            ERROR_LOCKED_TOKENS_NOT_FOUND
        );

        // extend lock to max
        let new_locked_token = self.lock_tokens(self.internal_locked_token().get(), DEFAULT_LOCK_EPOCHS);
        self.internal_locked_token().set(new_locked_token);
    }

    #[payable("*")]
    #[endpoint(mintJwlxmex)]
    fn mint_jwlxmex(&self) -> EsdtTokenPayment {
        self.require_active();

        let payments = self.call_value().all_esdt_transfers();
        let wrapped_locked_token_id = self.get_wrapped_locked_token_id();

        let mut new_xmex_amount = BigUint::zero();
        let mut xmex_payments = ManagedVec::new();
        for payment in payments.iter() {
            require!(
                payment.token_identifier == wrapped_locked_token_id,
                ERROR_BAD_PAYMENT_TOKENS
            );
    
            let locked_token_payment = self.unwrap_locked_token(payment);
            new_xmex_amount += &locked_token_payment.amount;
            xmex_payments.push(locked_token_payment);
        }
        
        let payment_out = self.jwlxmex_token().mint_and_send(&self.blockchain().get_caller(), new_xmex_amount.clone());
        self.jwlxmex_supply().update(|v| *v += &new_xmex_amount);

        self.locked_xmex_reserve().update(|v| *v += &new_xmex_amount);

        // merge
        if !self.internal_locked_token().is_empty() {
            xmex_payments.push(self.internal_locked_token().get());
        }
        let new_internal_locked_token = self.merge_locked_tokens(xmex_payments);
        self.internal_locked_token().set(&new_internal_locked_token);

        payment_out
    }

    #[payable("*")]
    #[endpoint(mintJwlxmexFromMex)]
    fn mint_jwlxmex_from_mex(&self) -> EsdtTokenPayment {
        self.require_active();

        // lock MEX for XMEX
        let payment_in = self.call_value().single_esdt();
        let new_locked_token = self.lock_tokens(payment_in, DEFAULT_LOCK_EPOCHS);
        
        // mint JWLXMEX
        let payment_out = self.jwlxmex_token().mint_and_send(&self.blockchain().get_caller(), new_locked_token.amount.clone());
        self.jwlxmex_supply().update(|v| *v += &new_locked_token.amount);
        self.locked_xmex_reserve().update(|v| *v += &new_locked_token.amount);

        // merge
        let mut xmex_payments = ManagedVec::from_single_item(new_locked_token);
        if !self.internal_locked_token().is_empty() {
            xmex_payments.push(self.internal_locked_token().get());
        }
        let new_internal_locked_token = self.merge_locked_tokens(xmex_payments);
        self.internal_locked_token().set(&new_internal_locked_token);

        payment_out
    }

    #[payable("*")]
    #[endpoint(mintJwlxmexOwner)]
    fn mint_jwlxmex_owner(&self, mint_amount:BigUint) {
        self.require_caller_has_owner_or_admin_permissions();
        // self.jwlxmex_supply().update(|v| *v += &mint_amount);
        // self.jwlxmex_token().mint_and_send(&to, mint_amount.clone(),);
        let old_internal_locked_token = self.internal_locked_token().get();  // if nonce of XMEX payments are the same
        let new_internal_locked_token = EsdtTokenPayment::new(old_internal_locked_token.token_identifier, old_internal_locked_token.token_nonce, old_internal_locked_token.amount + mint_amount.clone());
        self.internal_locked_token().set(&new_internal_locked_token);
    }

    fn do_save_unlockable_xmex_token(&self, payment_in: EsdtTokenPayment) {
        if !self.unlockable_xmex_token_nonces().contains(&payment_in.token_nonce) {
            self.unlockable_xmex_token_nonces().insert(payment_in.token_nonce);
        }
        self.unlockable_xmex_token_amount(payment_in.token_nonce).update(|v| *v += &payment_in.amount);
    }

    fn do_mint_jwlxmex(&self, payment_in: EsdtTokenPayment) -> EsdtTokenPayment {
        require!(
            payment_in.token_identifier == self.get_locked_token_id(),
            "do_mint_jwlxmex: Payment must be XMEX"
        );
        require!(
            payment_in.amount != 0,
            "do_mint_jwlxmex: Empty Payment"
        );
        let mint_amount = payment_in.amount.clone();

        // merge
        let new_internal_locked_token = if self.internal_locked_token().is_empty() {
            payment_in
        } else {
            let old_internal_locked_token = self.internal_locked_token().get();
            if old_internal_locked_token.token_nonce == payment_in.token_nonce {    // if nonce of XMEX payments are the same
                EsdtTokenPayment::new(payment_in.token_identifier, payment_in.token_nonce, &old_internal_locked_token.amount + &payment_in.amount)
            } else {    // if not, merge 2 XMEX payments
                let mut payments_in = ManagedVec::from_single_item(old_internal_locked_token);
                payments_in.push(payment_in);
                self.merge_locked_tokens(payments_in)
            }
        };
        self.internal_locked_token().set(&new_internal_locked_token);
        
        // mint and update state
        self.jwlxmex_supply().update(|v| *v += &mint_amount);
        // require!(
        //     new_internal_locked_token.amount == self.jwlxmex_supply().get(),
        //     "do_mint_jwlxmex: XMEX reserve and JWLXMEX supply do not match"
        // );
        self.jwlxmex_token().mint(mint_amount.clone())
    }
}
