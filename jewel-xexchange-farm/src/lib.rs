#![no_std]

multiversx_sc::imports!();

pub mod contexts;
pub mod interactors;
pub mod logic;
pub mod errors;
pub mod jxf_config;
pub mod constants;

use constants::FEE_COLLECTOR_COUNT;
use contexts::*;
use permissions_module::Permissions;

#[multiversx_sc::contract]
pub trait JewelXexchangeFarmContract:
    utils::UtilsModule
    + permissions_module::PermissionsModule
    + energy_query::EnergyQueryModule
    // + lkmex_transfer::energy_transfer::EnergyTransferModule
    // + legacy_token_decode_module::LegacyTokenDecodeModule
    // + locked_token_wrapper::wrapped_token::WrappedTokenModule
    // + simple_lock::token_attributes::TokenAttributesModule
    + token_send::TokenSendModule
    + multiversx_sc_modules::default_issue_callbacks::DefaultIssueCallbacksModule
    + jxf_config::JxfConfigModule
    + interactors::locked_token_interactor::LockedTokenInteractorModule
    + interactors::farm_interactor::FarmInteractorModule
    + interactors::energy_update_interactor::EnergyUpdateInteractorModule
    + interactors::pair_interactor::PairInteractorModule
    + logic::locked_token_logic::LockedTokenLogicModule
    + logic::farm_logic::FarmLogicModule
    + logic::fee_collector_logic::FeesCollectorLogicModule
    + logic::stake_logic::StakeLogicModule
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

        let caller = self.blockchain().get_caller();
        self.add_permissions(caller, Permissions::OWNER);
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

    #[view(viewFarms)]
    fn view_farms(&self) -> ManagedVec<Self::Api, FarmContext<Self::Api>> {
        self.farm_addresses()
            .iter()
            .map(|farm_addr| FarmContext {
                farm_address: farm_addr.clone(),
                farm_token_id: self.get_farm_token(&farm_addr),
                farming_token_id: self.get_farming_token(&farm_addr),
                division_safety_constant: self.get_division_safety_constant(&farm_addr),
                minimum_farming_epochs: self.get_minimum_farming_epochs(&farm_addr),

                farm_state: self.farm_state(&farm_addr).get(),

                pair_address: self.pair_address(&farm_addr).get(),   // swap pool
                min_deposit_base_token: self.min_deposit_base_token(&farm_addr).get(),
                min_deposit_base_amount: self.min_deposit_base_amount(&farm_addr).get(),
            })
            .collect::<ManagedVec<Self::Api, FarmContext<Self::Api>>>()
    }
}
