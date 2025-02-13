#![no_std]

multiversx_sc::imports!();

pub mod contexts;
pub mod interactors;
pub mod logic;
pub mod config;
pub mod constants;
pub mod errors;
pub mod storage;
pub mod utils;

use constants::FEE_COLLECTOR_COUNT;
use contexts::{*, common::{BaseContext, StatsContext, FarmContext, FarmTokenContext, UnlockableXmexContext}};

use crate::{contexts::common::WrappedFarmTokenAttributes};

#[multiversx_sc::contract]
pub trait JewelXexchangeFarmContract:
    permissions_module::PermissionsModule
    + state_module::StateModule
    + send_tokens_module::SendTokensModule
    + multiversx_sc_modules::default_issue_callbacks::DefaultIssueCallbacksModule
    + crate::storage::StorageModule
    + crate::config::ConfigModule
    + crate::utils::UtilsModule
    + crate::interactors::fee_collector_interactor::FeeCollectorInteractorModule
    + crate::interactors::locked_token_interactor::LockedTokenInteractorModule
    + crate::interactors::energy_update_interactor::EnergyUpdateInteractorModule
    + crate::interactors::farm_interactor::FarmInteractorModule
    + crate::interactors::pair_interactor::PairInteractorModule
    + crate::interactors::jewel_swap_router_interactor::JewelSwapRouterInteractorModule
    + crate::interactors::token_unstake_interactor::TokenUnstakeInteractorModule
    + crate::logic::locked_token_logic::LockedTokenLogicModule
    + crate::logic::farm_logic::FarmLogicModule
    + crate::logic::stake_logic::StakeLogicModule
    + crate::logic::zap::ZapLogicModule
{
    #[init]
    fn init(&self) {}

    #[upgrade]
    fn upgrade(&self) {}

    #[view(viewBaseContext)]
    fn view_base_context(&self) -> BaseContext<Self::Api> {
        let mut fee_percents = ManagedVec::new();
        let mut fee_addresses = ManagedVec::new();
        for i in 0..FEE_COLLECTOR_COUNT {
            fee_percents.push(self.fee_percent(i).get());
            fee_addresses.push(self.fee_address(i).get());
        }

        BaseContext {
            energy_update_sc_address: self.energy_update_sc_address().get(),
            energy_factory_address: self.energy_factory_address().get(),
            fees_collector_sc_address: self.fees_collector_sc_address().get(),
            locked_token_wrapper_sc_address: self.locked_token_wrapper_sc_address().get(),

            wrapped_farm_token: self.wrapped_farm_token().get_token_id(),
            unstake_farm_token: self.unstake_farm_token().get_token_id(),
            jwlxmex_token: self.jwlxmex_token().get_token_id(),
            sjwlxmex_token: self.sjwlxmex_token().get_token_id(),

            fee_percents,
            fee_addresses,
        }
    }

    #[view(viewStatsContext)]
    fn view_stats_context(&self) -> StatsContext<Self::Api> {
        let internal_locked_token = if self.internal_locked_token().is_empty() {
            EsdtTokenPayment::new(self.get_locked_token_id(), 0, BigUint::zero())
        } else {
            self.internal_locked_token().get()
        };

        StatsContext {
            locked_xmex_reserve: self.locked_xmex_reserve().get(),
            jwlxmex_supply: self.jwlxmex_supply().get(),
            jwlxmex_pool_reserve: self.jwlxmex_pool_reserve().get(),
            sjwlxmex_pool_reserve: self.sjwlxmex_pool_reserve().get(),
            internal_locked_token,
        }
    }

    #[view(viewFarm)]
    fn view_farm(&self, farm_address: ManagedAddress) -> FarmContext<Self::Api> {
        let farm_token_payment = self.farm_token_payment(&farm_address).get();
        let farm_unstaked_reserve = self.farm_unstaked_reserve(&farm_address).get();

        let pair_address = self.pair_address(&farm_address).get();
        let pair_context = self.call_pair_get_context(&pair_address, &farm_address);
        let mut pair_token_ids = ManagedVec::new();
        pair_token_ids.push(pair_context.first_token_id.clone());
        pair_token_ids.push(pair_context.second_token_id.clone());
        pair_token_ids.push(pair_context.lp_token_id.clone());

        let lp_token_amount = &farm_token_payment.amount + &farm_unstaked_reserve;
        let first_token_amount = &pair_context.first_token_reserve * &lp_token_amount / &pair_context.lp_token_supply;
        let second_token_amount = &pair_context.second_token_reserve * &lp_token_amount / &pair_context.lp_token_supply;
        let mut pair_token_amounts = ManagedVec::new();
        pair_token_amounts.push(first_token_amount);
        pair_token_amounts.push(second_token_amount);
        pair_token_amounts.push(lp_token_amount);

        FarmContext {
            farm_token_id: self.get_farm_token(&farm_address),
            farming_token_id: self.get_farming_token(&farm_address),
            division_safety_constant: self.get_division_safety_constant(&farm_address),
            minimum_farming_epochs: self.get_minimum_farming_epochs(&farm_address),

            farm_token_payment,
            farm_unstaked_reserve,
            farm_reward_reserve: self.farm_reward_reserve(&farm_address).get(),
            farm_rps: self.farm_rps(&farm_address).get(),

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

    #[view(viewFarmTokenContext)]
    fn view_farm_token_context(
        &self,
        token_attributes_vec: ManagedVec<WrappedFarmTokenAttributes<Self::Api>>,
        token_amounts: ManagedVec<BigUint>,
    ) -> FarmTokenContext<Self::Api> {
        let mut token_amounts_iter = token_amounts.iter();
        let mut user_reward_amounts_vec = ManagedVec::new();
        let mut pair_token_payments_vec = ManagedVec::new();
        for token_attributes in token_attributes_vec.iter() {
            let token_amount = token_amounts_iter.next().unwrap().clone_value();
            let farm_address = token_attributes.farm_address.clone();

            let pair_address = self.pair_address(&farm_address).get();
            let pair_context = self.call_pair_get_context(&pair_address, &farm_address);

            
            let lp_token_amount = token_amount.clone();
            let first_token_amount = &pair_context.first_token_reserve * &lp_token_amount / &pair_context.lp_token_supply;
            let second_token_amount = &pair_context.second_token_reserve * &lp_token_amount / &pair_context.lp_token_supply;
            let mut pair_token_payments = ManagedVec::new();
            pair_token_payments.push(EsdtTokenPayment::new(pair_context.first_token_id.clone(), 0, first_token_amount));
            pair_token_payments.push(EsdtTokenPayment::new(pair_context.second_token_id.clone(), 0, second_token_amount));
            pair_token_payments.push(EsdtTokenPayment::new(pair_context.lp_token_id.clone(), 0, lp_token_amount));  // add LP token at the end
            pair_token_payments_vec.push(pair_token_payments);

            //
            let reward_amount = self.compute_user_rewards_payment(
                &farm_address,
                &token_attributes,
                &token_amount,
                &self.get_division_safety_constant(&farm_address),
            ).amount;
            user_reward_amounts_vec.push(reward_amount)
        }

        FarmTokenContext {
            user_reward_amounts_vec,
            pair_token_payments_vec,
        }
    }

    #[view(viewUnlockableXmex)]
    fn view_unlockable_xmex(&self) -> ManagedVec<Self::Api, UnlockableXmexContext<Self::Api>> {
        let mut unlockable_tokens = ManagedVec::new();
        for unlockable_xmex_token_nonce in self.unlockable_xmex_token_nonces().iter() {
            let context = UnlockableXmexContext {
                token_nonce: unlockable_xmex_token_nonce,
                token_amount: self.unlockable_xmex_token_amount(unlockable_xmex_token_nonce).get(),
            };

            unlockable_tokens.push(context);
        }

        unlockable_tokens
    }
}
