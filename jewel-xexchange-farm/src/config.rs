multiversx_sc::imports!();
multiversx_sc::derive_imports!();

use crate::errors::*;
use crate::constants::*;

#[multiversx_sc::module]
pub trait ConfigModule: // Jewel xExchange Farm Config
    permissions_module::PermissionsModule
    + state_module::StateModule
    + crate::utils::UtilsModule
    + crate::storage::StorageModule
    + crate::interactors::locked_token_interactor::LockedTokenInteractorModule
    + crate::interactors::farm_interactor::FarmInteractorModule
    + crate::interactors::pair_interactor::PairInteractorModule
{
    #[only_owner]
    #[endpoint(initConfig)]
    fn init_config(
        &self,
        energy_update_sc_address: ManagedAddress,
        energy_factory_address: ManagedAddress,
        fees_collector_sc_address: ManagedAddress,
        locked_token_wrapper_sc_address: ManagedAddress,
    ) {
        self.energy_update_sc_address().set(&energy_update_sc_address);
        self.energy_factory_address().set(&energy_factory_address);
        self.fees_collector_sc_address().set(&fees_collector_sc_address);
        self.locked_token_wrapper_sc_address().set(&locked_token_wrapper_sc_address);
    }

    #[only_owner]
    #[payable("EGLD")]
    #[endpoint(registerWrappedFarmToken)]
    fn register_wrapped_farm_token(&self) {
        let payment_amount = self.call_value().egld_value().clone_value();
        self.wrapped_farm_token().issue_and_set_all_roles(
            EsdtTokenType::Meta,
            payment_amount,
            ManagedBuffer::from(WRAPPED_FARM_TOKEN_NAME),
            ManagedBuffer::from(WRAPPED_FARM_TOKEN_TICKER),
            DEFAULT_NUM_DECIMALS,
            None,
        );
    }

    #[only_owner]
    #[payable("EGLD")]
    #[endpoint(registerUnstakeFarmToken)]
    fn register_unstake_farm_token(&self) {
        let payment_amount = self.call_value().egld_value().clone_value();
        self.unstake_farm_token().issue_and_set_all_roles(
            EsdtTokenType::Meta,
            payment_amount,
            ManagedBuffer::from(UNSTAKE_FARM_TOKEN_NAME),
            ManagedBuffer::from(UNSTAKE_FARM_TOKEN_TICKER),
            DEFAULT_NUM_DECIMALS,
            None,
        );
    }

    #[only_owner]
    #[payable("EGLD")]
    #[endpoint(registerJwlxmexToken)]
    fn register_jwlxmex_token(&self) {
        let payment_amount = self.call_value().egld_value().clone_value();
        self.jwlxmex_token().issue_and_set_all_roles(
            payment_amount,
            ManagedBuffer::from(JWLXMEX_TOKEN_NAME),
            ManagedBuffer::from(JWLXMEX_TOKEN_TICKER),
            DEFAULT_NUM_DECIMALS,
            None,
        );
    }

    #[only_owner]
    #[payable("EGLD")]
    #[endpoint(registerSjwlxmexToken)]
    fn register_sjwlxmex_token(&self) {
        let payment_amount = self.call_value().egld_value().clone_value();
        self.sjwlxmex_token().issue_and_set_all_roles(
            payment_amount,
            ManagedBuffer::from(SJWLXMEX_TOKEN_NAME),
            ManagedBuffer::from(SJWLXMEX_TOKEN_TICKER),
            DEFAULT_NUM_DECIMALS,
            None,
        );
    }

    #[endpoint(setFeeDistribution)]
    fn set_fee_distribution(
        &self,
        items: MultiValueEncoded<MultiValue2<ManagedAddress, u64>>
    ) {
        self.require_caller_has_owner_or_admin_permissions();

        require!(
            items.len() == FEE_COLLECTOR_COUNT,
            "Number of fee collectors must be {}",
            FEE_COLLECTOR_COUNT
        );

        let mut percent_sum: u64 = 0;
        let mut fee_address_id = 0;
        for (address, fee_percent) in items.into_iter().map(|v| v.into_tuple()) {
            self.fee_percent(fee_address_id).set(fee_percent);
            self.fee_address(fee_address_id).set(&address);
            percent_sum += fee_percent;

            fee_address_id += 1;
        }
        require!(
            percent_sum <= MAX_PERCENTAGE,
            "Sum of fee percents cannot exceed 100%"
        );
    }

    /// Endpoint that allows the owner or a trustworthy admin address to add a new farm
    #[endpoint(addFarm)]
    fn add_farm(
        &self,
        farm_address: ManagedAddress,   // farm
        pair_address: ManagedAddress,   // swap pool
        min_deposit_base_token: TokenIdentifier,
        min_deposit_base_amount: BigUint,
    ) {
        self.require_caller_has_owner_or_admin_permissions();

        // validation
        {
            let farm_fti = self.get_farming_token(&farm_address);
            let pair_lpti = self.call_pair_get_lp_token_id(&pair_address);
            require!(
                farm_fti == pair_lpti,
                "add_farms: farm and pair do not have the same token. ({}, {})",
                farm_fti, pair_lpti
            );
            let pair_first_token_id = self.call_pair_get_first_token_id(&pair_address);
            let pair_second_token_id = self.call_pair_get_second_token_id(&pair_address);
            require!(
                min_deposit_base_token == pair_first_token_id || min_deposit_base_token == pair_second_token_id,
                "add_farms: Bad min_deposit_base_token. ({}, {}, {})",
                min_deposit_base_token, pair_first_token_id,pair_second_token_id
            );
        }

        require!(!self.farm_addresses().contains(&farm_address), ERROR_FARM_ALREADY_DEFINED);
        self.require_sc_address(&farm_address);

        self.farm_token_payment(&farm_address).set(EsdtTokenPayment::new(
            self.get_farm_token(&farm_address),
            0,
            BigUint::zero(),
        ));
        self.pair_address(&farm_address).set(pair_address);
        self.min_deposit_base_token(&farm_address).set(&min_deposit_base_token);
        self.min_deposit_base_amount(&farm_address).set(&min_deposit_base_amount);
        self.farm_addresses().insert(farm_address);
    }

    #[endpoint(updateFarm)]
    fn update_farm(
        &self,
        farm_address: ManagedAddress,   // farm
        pair_address: ManagedAddress,   // swap pool
        min_deposit_base_token: TokenIdentifier,
        min_deposit_base_amount: BigUint,
    ) {
        self.require_caller_has_owner_or_admin_permissions();

        // validation
        {
            let farm_fti = self.get_farming_token(&farm_address);
            let pair_lpti = self.call_pair_get_lp_token_id(&pair_address);
            require!(
                farm_fti == pair_lpti,
                "add_farms: farm and pair do not have the same token. ({}, {})",
                farm_fti, pair_lpti
            );
            let pair_first_token_id = self.call_pair_get_first_token_id(&pair_address);
            let pair_second_token_id = self.call_pair_get_second_token_id(&pair_address);
            require!(
                min_deposit_base_token == pair_first_token_id || min_deposit_base_token == pair_second_token_id,
                "add_farms: Bad min_deposit_base_token. ({}, {}, {})",
                min_deposit_base_token, pair_first_token_id,pair_second_token_id
            );
        }

        require!(self.farm_addresses().contains(&farm_address), "farm does not exist");
        self.require_sc_address(&farm_address);

        self.farm_token_payment(&farm_address).set(EsdtTokenPayment::new(
            self.get_farm_token(&farm_address),
            0,
            BigUint::zero(),
        ));
        self.pair_address(&farm_address).set(pair_address);
        self.min_deposit_base_token(&farm_address).set(&min_deposit_base_token);
        self.min_deposit_base_amount(&farm_address).set(&min_deposit_base_amount);
        self.farm_addresses().insert(farm_address);
    }

    /// Endpoint that allows the owner or a trustworthy admin address to remove a farm, if no funds were deposited
    /// It can be updated to have a more enforcing approach, by properly sending the funds back to the users, before removing the farm
    #[endpoint(removeFarm)]
    fn remove_farm(&self, farm_address: ManagedAddress) {
        self.require_caller_has_owner_or_admin_permissions();

        require!(self.farm_addresses().contains(&farm_address), ERROR_FARM_DOES_NOT_EXIST);
        require!(self.farm_token_payment(&farm_address).get().amount == 0, ERROR_FARM_HAS_FUNDS);
        self.farm_addresses().swap_remove(&farm_address);
    }

    #[endpoint(setMinDepositValues)]
    fn set_min_deposit_values(
        &self,
        items: MultiValueEncoded<MultiValue3<ManagedAddress, TokenIdentifier, BigUint>>, // farm_id, min_deposit_base_token, min_deposit_base_amount
    ) {
        self.require_caller_has_owner_or_admin_permissions();

        for (farm_address, min_deposit_base_token, min_deposit_base_amount) in items.into_iter().map(|v| v.into_tuple()) {
            self.min_deposit_base_token(&farm_address).set(&min_deposit_base_token);
            self.min_deposit_base_amount(&farm_address).set(&min_deposit_base_amount);
        }
    }

    #[endpoint(setFarmNonce)]
    fn set_farm_nonce(&self, farm_address: ManagedAddress) {
        let farm_token_payment = self.farm_token_payment(&farm_address).get();
        if farm_token_payment.amount == 0 {
            return;
        }
        let new_token_nonce = farm_token_payment.token_nonce + 1;
        let balance = self.blockchain().get_esdt_balance(&self.blockchain().get_sc_address(), &farm_token_payment.token_identifier, new_token_nonce);
        require!(
            balance == farm_token_payment.amount,
            "SC does not own such nonce"
        );
        self.farm_token_payment(&farm_address).set(
            EsdtTokenPayment::new(farm_token_payment.token_identifier, new_token_nonce, farm_token_payment.amount)
        );
    }

    #[endpoint(setJewelSwapRouterAddress)]
    fn set_jewel_swap_router_address(
        &self,
        jewel_swap_router_address: ManagedAddress,
    ) {
        self.require_caller_has_owner_or_admin_permissions();

        self.jewel_swap_router_address().set(&jewel_swap_router_address);
    }

    #[endpoint(setConfigV2)]
    fn set_config_v2(
        &self,
        mex_token_id: TokenIdentifier,
        wegld_token_id: TokenIdentifier,
    ) {
        self.require_caller_has_owner_or_admin_permissions();

        self.mex_token_id().set(&mex_token_id);
        self.wegld_token_id().set(&wegld_token_id);
    }

    #[endpoint(setConfigV3)]
    fn set_config_v3(
        &self,
        token_unstake_sc_address: ManagedAddress,
        jwlxmex_min_price: BigUint,
    ) {
        self.require_caller_has_owner_or_admin_permissions();

        self.token_unstake_sc_address().set(&token_unstake_sc_address);
        self.jwlxmex_min_price().set(&jwlxmex_min_price);
    }
}
