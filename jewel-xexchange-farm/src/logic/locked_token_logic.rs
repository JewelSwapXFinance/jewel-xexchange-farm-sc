multiversx_sc::imports!();

use crate::errors::{ERROR_BAD_PAYMENT_TOKENS, ERROR_LOCKED_TOKENS_NOT_FOUND};
use crate::constants::DEFAULT_LOCK_EPOCHS;

#[multiversx_sc::module]
pub trait LockedTokenLogicModule:
    permissions_module::PermissionsModule
    + state_module::StateModule
    + send_tokens_module::SendTokensModule
    + crate::storage::StorageModule
    + crate::utils::UtilsModule
    + crate::interactors::energy_query_interactor::EnergyQueryInteractorModule
    + crate::interactors::locked_token_interactor::LockedTokenInteractorModule
    + crate::interactors::energy_update_interactor::EnergyUpdateInteractorModule
{
    /// Endpoint that allows the owner to lock tokens in order to get energy for the contract
    /// It can be further extended to receive tokens from multiple whitelisted addresses, or to merge all locked tokens
    // #[payable("*")]
    // #[endpoint(lockEnergyTokens)]
    // fn lock_energy_tokens(&self, lock_epoch: u64) {
    //     let payment = self.call_value().single_esdt();
    //     let base_token_id = self.get_base_token_id();
    //     require!(
    //         payment.token_identifier == base_token_id,
    //         ERROR_BAD_PAYMENT_TOKENS
    //     );

    //     let new_locked_tokens = self.lock_tokens(payment, lock_epoch);
    //     self.internal_locked_tokens()
    //         .update(|locked_tokens| locked_tokens.push(new_locked_tokens));
    // }

    /// Endpoint that can extend the locking period of all the locked tokens to a specific epoch
    /// It can also receive an optional nonce argument, to only extend the lock period of a single token
    #[endpoint(extendLockPeriod)]
    fn extend_lock_period(&self) {
        self.require_active();

        let locked_tokens_mapper = self.internal_locked_tokens();
        require!(
            !locked_tokens_mapper.is_empty(),
            ERROR_LOCKED_TOKENS_NOT_FOUND
        );
        let initial_locked_tokens = locked_tokens_mapper.get();

        let mut new_locked_tokens = ManagedVec::new();
        for locked_token in initial_locked_tokens.iter() {
            let new_token = self.do_extend_lock_period(locked_token);
            new_locked_tokens.push(new_token);
        }

        locked_tokens_mapper.set(new_locked_tokens);

        // update farms energy
        self.update_farms_energy();
    }

    fn do_extend_lock_period(&self, token_payment: EsdtTokenPayment) ->EsdtTokenPayment {
        self.lock_tokens(token_payment, DEFAULT_LOCK_EPOCHS)
    }

    #[payable("*")]
    #[endpoint(mintJwlxmex)]
    fn mint_jwlxmex(&self) {
        self.require_active();

        let payments = self.call_value().all_esdt_transfers();
        let wrapped_locked_token_id = self.get_wrapped_locked_token_id();

        let mut new_xmex_amount = BigUint::zero();
        for payment in payments.iter() {
            require!(
                payment.token_identifier == wrapped_locked_token_id,
                ERROR_BAD_PAYMENT_TOKENS
            );
    
            let locked_token_payment = self.unwrap_locked_token(payment);
            new_xmex_amount += &locked_token_payment.amount;

            self.internal_locked_tokens()
                .update(|locked_tokens| locked_tokens.push(locked_token_payment));
        }
        
        self.jwlxmex_token().mint_and_send(&self.blockchain().get_caller(), new_xmex_amount.clone());
        self.jwlxmex_supply().update(|v| *v += &new_xmex_amount);

        self.locked_xmex_reserve().update(|v| *v += &new_xmex_amount);

        // merge and extend lock to max
        self.merge_and_extend_lock();

        // update farms energy
        self.update_farms_energy();
    }

    fn do_mint_jwlxmex(&self, locked_token_payment: EsdtTokenPayment) -> EsdtTokenPayment {
        require!(
            locked_token_payment.token_identifier == self.get_locked_token_id(),
            "do_mint_jwlxmex: Payment must be XMEX"
        );
        let mint_amount = locked_token_payment.amount.clone();

        if mint_amount != 0 {
            // merge
            self.internal_locked_tokens().update(|locked_tokens| locked_tokens.push(locked_token_payment));
            self.merge_internal_locked_tokens();

            self.locked_xmex_reserve().update(|v| *v += &mint_amount);
            
            self.jwlxmex_token().mint(mint_amount.clone());
            self.jwlxmex_supply().update(|v| *v += &mint_amount);
        }

        EsdtTokenPayment::new(
            self.jwlxmex_token().get_token_id(),
            0,
            mint_amount
        )
    }

    fn merge_and_extend_lock(&self) {
        let old_locked_tokens = self.internal_locked_tokens().get();
        let merged_locked_token = self.merge_locked_tokens(old_locked_tokens);
        let new_locked_token = self.do_extend_lock_period(merged_locked_token);
        self.internal_locked_tokens().set(ManagedVec::from_single_item(new_locked_token));
    }

    fn merge_internal_locked_tokens(&self) {
        let old_locked_tokens = self.internal_locked_tokens().get();
        if old_locked_tokens.len() <= 0 { return; }
        let merged_locked_token = self.merge_locked_tokens(old_locked_tokens);
        self.internal_locked_tokens().set(ManagedVec::from_single_item(merged_locked_token));
    }
}
