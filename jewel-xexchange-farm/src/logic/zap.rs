multiversx_sc::imports!();

use crate::contexts::pair_context::PairContext;
use crate::constants::*;

#[multiversx_sc::module]
pub trait ZapLogicModule:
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
