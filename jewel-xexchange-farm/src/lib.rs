#![no_std]

multiversx_sc::imports!();

pub mod common;
pub mod interactors;
pub mod logic;
pub mod jxf_config;
pub mod constants;

use permissions_module::Permissions;

#[multiversx_sc::contract]
pub trait JewelXexchangeFarmContract:
    utils::UtilsModule
    + permissions_module::PermissionsModule
    + energy_query::EnergyQueryModule
    + lkmex_transfer::energy_transfer::EnergyTransferModule
    + legacy_token_decode_module::LegacyTokenDecodeModule
    + locked_token_wrapper::wrapped_token::WrappedTokenModule
    + simple_lock::token_attributes::TokenAttributesModule
    + token_send::TokenSendModule
    + multiversx_sc_modules::default_issue_callbacks::DefaultIssueCallbacksModule
    + jxf_config::JxfConfigModule
    + interactors::locked_token_interactor::LockedTokenInteractorModule
    + interactors::farm_interactor::FarmInteractorModule
    + interactors::metastaking_interactor::MetastakingInteractorModule
    + logic::locked_token_logic::LockedTokenLogicModule
    + logic::farm_logic::FarmInteractionsModule
    + logic::metastaking_logic::MetastakingLogicModule
    + logic::fee_collector_logic::FeesCollectorLogicModule
{
    #[init]
    fn init(
        &self,
        energy_factory_address: ManagedAddress,
        fees_collector_sc_address: ManagedAddress,
        locked_token_wrapper_sc_address: ManagedAddress,
        exit_penalty_percent: u64,
    ) {
        self.require_sc_address(&energy_factory_address);
        self.require_sc_address(&fees_collector_sc_address);
        self.require_sc_address(&locked_token_wrapper_sc_address);

        // self.energy_factory_address()
        //     .set_if_empty(energy_factory_address);
        // self.fees_collector_sc_address()
        //     .set_if_empty(fees_collector_sc_address);
        self.locked_token_wrapper_sc_address()
            .set_if_empty(locked_token_wrapper_sc_address);
        self.set_exit_penalty_percent(exit_penalty_percent);

        let caller = self.blockchain().get_caller();
        self.add_permissions(caller, Permissions::OWNER);
    }
}
