multiversx_sc::imports!();

use common_structs::PaymentsVec;

use crate::{common::errors::{ERROR_BAD_PAYMENT_TOKENS, ERROR_LOCKED_TOKENS_NOT_FOUND}, constants::DEFAULT_LOCK_EPOCHS};

#[multiversx_sc::module]
pub trait StakeLogicModule:
    utils::UtilsModule
    + permissions_module::PermissionsModule
    + token_send::TokenSendModule
    + crate::jxf_config::JxfConfigModule
{
    #[payable("*")]
    #[endpoint]
    fn deposit(&self) -> EsdtTokenPayment {
        let caller = self.blockchain().get_caller();
        let payment = self.call_value().single_esdt();
        require!(
            payment.token_identifier == self.jwlmex_token().get_token_id(),
            ERROR_BAD_PAYMENT_TOKENS,
        );

        let jwlmex_pool_reserve = self.jwlmex_pool_reserve().get();
        let sjwlmex_pool_reserve = self.sjwlmex_pool_reserve().get();
        let mint_sjwlmex_amount = if sjwlmex_pool_reserve == 0 {
            payment.amount.clone()
        } else {
            &payment.amount * &sjwlmex_pool_reserve / &jwlmex_pool_reserve
        };

        // mint
        self.sjwlmex_token().mint_and_send(&caller, mint_sjwlmex_amount.clone());
        self.jwlmex_pool_reserve().update(|v| *v += &payment.amount);
        self.sjwlmex_pool_reserve().update(|v| *v += &mint_sjwlmex_amount);

        EsdtTokenPayment::new(self.sjwlmex_token().get_token_id(), 0, mint_sjwlmex_amount)
    }

    #[payable("*")]
    #[endpoint]
    fn withdraw(&self) -> EsdtTokenPayment {
        let caller = self.blockchain().get_caller();
        let payment = self.call_value().single_esdt();
        require!(
            payment.token_identifier == self.sjwlmex_token().get_token_id(),
            ERROR_BAD_PAYMENT_TOKENS,
        );

        let jwlmex_pool_reserve = self.jwlmex_pool_reserve().get();
        let sjwlmex_pool_reserve = self.sjwlmex_pool_reserve().get();
        let return_jwlmex_amount = &payment.amount * &jwlmex_pool_reserve / &sjwlmex_pool_reserve;

        // burn
        self.sjwlmex_token().burn(&payment.amount);
        self.jwlmex_pool_reserve().update(|v| *v -= &return_jwlmex_amount);
        self.sjwlmex_pool_reserve().update(|v| *v -= &payment.amount);

        // send
        let payment_out = EsdtTokenPayment::new(self.jwlmex_token().get_token_id(), 0, return_jwlmex_amount);
        self.send_payment_non_zero(&caller, &payment_out);

        payment_out
    }
}
