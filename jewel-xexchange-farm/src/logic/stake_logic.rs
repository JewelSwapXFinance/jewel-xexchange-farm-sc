multiversx_sc::imports!();

use crate::errors::ERROR_BAD_PAYMENT_TOKENS;

#[multiversx_sc::module]
pub trait StakeLogicModule:
    permissions_module::PermissionsModule
    + state_module::StateModule
    + crate::utils::UtilsModule
    + send_tokens_module::SendTokensModule
    + crate::storage::StorageModule
{
    #[payable("*")]
    #[endpoint]
    fn stake(&self) -> EsdtTokenPayment {
        let caller = self.blockchain().get_caller();
        let payment = self.call_value().single_esdt();
        require!(
            payment.token_identifier == self.jwlxmex_token().get_token_id(),
            ERROR_BAD_PAYMENT_TOKENS,
        );

        let jwlxmex_pool_reserve = self.jwlxmex_pool_reserve().get();
        let sjwlxmex_pool_reserve = self.sjwlxmex_pool_reserve().get();
        let mint_sjwlxmex_amount = if sjwlxmex_pool_reserve == 0 {
            payment.amount.clone()
        } else {
            &payment.amount * &sjwlxmex_pool_reserve / &jwlxmex_pool_reserve
        };

        // mint
        self.sjwlxmex_token().mint_and_send(&caller, mint_sjwlxmex_amount.clone());
        self.jwlxmex_pool_reserve().update(|v| *v += &payment.amount);
        self.sjwlxmex_pool_reserve().update(|v| *v += &mint_sjwlxmex_amount);

        EsdtTokenPayment::new(self.sjwlxmex_token().get_token_id(), 0, mint_sjwlxmex_amount)
    }

    #[payable("*")]
    #[endpoint]
    fn unstake(&self) -> EsdtTokenPayment {
        let caller = self.blockchain().get_caller();
        let payment = self.call_value().single_esdt();
        require!(
            payment.token_identifier == self.sjwlxmex_token().get_token_id(),
            ERROR_BAD_PAYMENT_TOKENS,
        );

        let jwlxmex_pool_reserve = self.jwlxmex_pool_reserve().get();
        let sjwlxmex_pool_reserve = self.sjwlxmex_pool_reserve().get();
        let return_jwlxmex_amount = &payment.amount * &jwlxmex_pool_reserve / &sjwlxmex_pool_reserve;

        // burn
        self.sjwlxmex_token().burn(&payment.amount);
        self.jwlxmex_pool_reserve().update(|v| *v -= &return_jwlxmex_amount);
        self.sjwlxmex_pool_reserve().update(|v| *v -= &payment.amount);

        // send
        let payment_out = EsdtTokenPayment::new(self.jwlxmex_token().get_token_id(), 0, return_jwlxmex_amount);
        self.send_payment_non_zero(&caller, &payment_out);

        payment_out
    }

    #[payable("*")]
    #[endpoint(addStakingRewards)]
    fn add_staking_rewards(&self) {
        let payment = self.call_value().single_esdt();
        require!(
            payment.token_identifier == self.jwlxmex_token().get_token_id(),
            ERROR_BAD_PAYMENT_TOKENS,
        );

        self.jwlxmex_pool_reserve().update(|v| *v += &payment.amount);
    }
}
