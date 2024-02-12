#![no_std]

multiversx_sc::imports!();

pub mod contexts;
pub mod interactors;
pub mod logic;
pub mod config;
pub mod constants;
pub mod errors;
pub mod storage;

use constants::FEE_COLLECTOR_COUNT;
use contexts::{*, common::{BaseContext, FarmContext, UserContext, FarmTokenAttributes}};

use crate::{contexts::common::WrappedFarmTokenAttributes, errors::ERROR_FARM_DOES_NOT_EXIST};

#[multiversx_sc::contract]
pub trait JewelXexchangeFarmContract:
    permissions_module::PermissionsModule
    + state_module::StateModule
    + utils_module::UtilsModule
    + send_tokens_module::SendTokensModule
    + multiversx_sc_modules::default_issue_callbacks::DefaultIssueCallbacksModule
    + crate::storage::StorageModule
    + crate::config::ConfigModule
    + crate::interactors::energy_query_interactor::EnergyQueryInteractorModule
    + crate::interactors::locked_token_interactor::LockedTokenInteractorModule
    + crate::interactors::farm_interactor::FarmInteractorModule
    + crate::interactors::energy_update_interactor::EnergyUpdateInteractorModule
    + crate::interactors::pair_interactor::PairInteractorModule
    + crate::logic::locked_token_logic::LockedTokenLogicModule
    + crate::logic::farm_logic::FarmLogicModule
    + crate::logic::fee_collector_logic::FeesCollectorLogicModule
    + crate::logic::stake_logic::StakeLogicModule
{
    #[init]
    fn init(
        &self,
        energy_factory_address: ManagedAddress,
        fees_collector_sc_address: ManagedAddress,
        locked_token_wrapper_sc_address: ManagedAddress,
        energy_update_sc_address: ManagedAddress,
    ) {
        self.require_sc_address(&energy_factory_address);
        self.require_sc_address(&fees_collector_sc_address);
        self.require_sc_address(&locked_token_wrapper_sc_address);
        self.require_sc_address(&energy_update_sc_address);

        self.energy_factory_address()
            .set_if_empty(energy_factory_address);
        self.fees_collector_sc_address()
            .set_if_empty(fees_collector_sc_address);
        self.locked_token_wrapper_sc_address()
            .set_if_empty(locked_token_wrapper_sc_address);
        self.energy_update_sc_address()
            .set_if_empty(energy_update_sc_address);
    }

    #[view(viewBaseContext)]
    fn view_base_context(&self) -> BaseContext<Self::Api> {
        let mut fee_percents = ManagedVec::new();
        let mut fee_addresses = ManagedVec::new();
        for i in 0..FEE_COLLECTOR_COUNT {
            fee_percents.push(self.fee_percent(i).get());
            fee_addresses.push(self.fee_address(i).get());
        }

        BaseContext {
            energy_factory_address: self.energy_factory_address().get(),
            fees_collector_sc_address: self.fees_collector_sc_address().get(),
            locked_token_wrapper_sc_address: self.locked_token_wrapper_sc_address().get(),
            energy_update_sc_address: self.energy_update_sc_address().get(),

            wrapped_farm_token: self.wrapped_farm_token().get_token_id(),
            unstake_farm_token: self.unstake_farm_token().get_token_id(),
            jwlmex_token: self.jwlmex_token().get_token_id(),
            sjwlmex_token: self.sjwlmex_token().get_token_id(),

            fee_percents,
            fee_addresses,
        }
    }

    #[view(viewFarm)]
    fn view_farm(&self, farm_address: ManagedAddress) -> FarmContext<Self::Api> {
        let pair_address = self.pair_address(&farm_address).get();
        let pair_context = self.call_pair_get_context(&pair_address, &farm_address);
        let mut pair_token_ids = ManagedVec::new();
        pair_token_ids.push(pair_context.first_token_id.clone());
        pair_token_ids.push(pair_context.second_token_id.clone());

        let farm_state = self.farm_state(&farm_address).get();
        let lp_token_amount = &farm_state.farm_staked_value + &farm_state.farm_unstaked_value;
        let first_token_amount = &pair_context.first_token_reserve * &lp_token_amount / &pair_context.lp_token_supply;
        let second_token_amount = &pair_context.second_token_reserve * &lp_token_amount / &pair_context.lp_token_supply;
        let mut pair_token_amounts = ManagedVec::new();
        pair_token_amounts.push(first_token_amount);
        pair_token_amounts.push(second_token_amount);

        FarmContext {
            farm_token_id: self.get_farm_token(&farm_address),
            farming_token_id: self.get_farming_token(&farm_address),
            division_safety_constant: self.get_division_safety_constant(&farm_address),
            minimum_farming_epochs: self.get_minimum_farming_epochs(&farm_address),

            farm_state,

            pair_address,   // swap pool
            pair_token_ids,
            pair_token_amounts,

            min_deposit_base_token: self.min_deposit_base_token(&farm_address).get(),
            min_deposit_base_amount: self.min_deposit_base_amount(&farm_address).get(),

            farm_address,
        }
    }

    #[view(viewFarms)]
    fn view_farms(&self) -> ManagedVec<Self::Api, FarmContext<Self::Api>> {
        self.farm_addresses()
            .iter()
            .map(|farm_address| self.view_farm(farm_address))
            .collect::<ManagedVec<Self::Api, FarmContext<Self::Api>>>()
    }

    #[view(viewUserContext)]
    fn view_user_context(
        &self,
        user_address: ManagedAddress,
        payments_in: ManagedVec<EsdtTokenPayment>,
        token_attributes_vec: ManagedVec<WrappedFarmTokenAttributes<Self::Api>>
    ) -> UserContext<Self::Api> {
        require!(
            payments_in.len() == token_attributes_vec.len(),
            "Length of payments_in and token_attributes_vec not match"
        );

        let mut payments_in_iter = payments_in.iter();
        let mut user_reward_amounts_vec = ManagedVec::new();
        let mut pair_token_payments_vec = ManagedVec::new();
        for token_attributes in token_attributes_vec.iter() {
            let payment_in = payments_in_iter.next().unwrap();
            let farm_address = token_attributes.farm_address;

            let pair_address = self.pair_address(&farm_address).get();
            let pair_context = self.call_pair_get_context(&pair_address, &farm_address);
            let farm_state = self.farm_state(&farm_address).get();
            require!(
                !self.farm_state(&farm_address).is_empty(),
                ERROR_FARM_DOES_NOT_EXIST
            );

            let lp_token_amount = &farm_state.farm_staked_value + &farm_state.farm_unstaked_value;
            let first_token_amount = &pair_context.first_token_reserve * &lp_token_amount / &pair_context.lp_token_supply;
            let second_token_amount = &pair_context.second_token_reserve * &lp_token_amount / &pair_context.lp_token_supply;
            let mut pair_token_payments = ManagedVec::new();
            pair_token_payments.push(EsdtTokenPayment::new(pair_context.first_token_id.clone(), 0, first_token_amount));
            pair_token_payments.push(EsdtTokenPayment::new(pair_context.second_token_id.clone(), 0, second_token_amount));
            pair_token_payments_vec.push(pair_token_payments);

            let farm_token_id = self.get_farm_token(&farm_address);
            let division_safety_constant = self.get_division_safety_constant(&farm_address);

            let farm_token_attributes: FarmTokenAttributes<Self::Api> = self.get_token_attributes(&farm_token_id, farm_state.farm_token_nonce);
            let reward_amount = self.calculate_rewards_for_given_position(
                &farm_address,
                self.blockchain().get_sc_address(),
                farm_state.farm_staked_value.clone(),
                farm_token_attributes,
            );
            user_reward_amounts_vec.push(reward_amount)
            // let rps_increase = self.compute_farm_rps_increase(
            //     &reward_amount,
            //     &farm_state.farm_staked_value,
            //     &division_safety_constant,
            // );
            // let new_rps = &farm_state.farm_rps + &rps_increase;
            
            // let user_reward_amount = if payment_in.amount == 0u64 {
            //     BigUint::zero()
            // } else {
            //     let token_rps = token_attributes.token_rps;
            //     if new_rps > token_rps {
            //         let rps_diff = &new_rps - &token_rps;
            //         &payment_in.amount * &rps_diff / division_safety_constant
            //     } else {
            //         BigUint::zero()
            //     }
            // };
            
            // user_reward_amounts_vec.push(user_reward_amount);
        }

        UserContext {
            user_reward_amounts_vec,
            pair_token_payments_vec,
            user_address,
        }
    }
}
