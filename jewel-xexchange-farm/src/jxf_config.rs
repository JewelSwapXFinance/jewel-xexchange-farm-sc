multiversx_sc::imports!();
multiversx_sc::derive_imports!();

use pair::config::MAX_PERCENTAGE;
use common_structs::Epoch;

use crate::errors::*;
use crate::common::FarmState;
use crate::constants::*;

#[multiversx_sc::module]
pub trait JxfConfigModule: // Jewel xExchange Farm Config
    utils::UtilsModule
    + permissions_module::PermissionsModule
{
    #[only_owner]
    #[payable("EGLD")]
    #[endpoint(registerWrappedFarmToken)]
    fn register_wrapped_farm_token(&self) {
        let payment_amount = self.call_value().egld_value();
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
        let payment_amount = self.call_value().egld_value();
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
    #[endpoint(registerJwlmexToken)]
    fn register_jwlmex_token(&self) {
        let payment_amount = self.call_value().egld_value();
        self.jwlmex_token().issue_and_set_all_roles(
            payment_amount,
            ManagedBuffer::from(JWLMEX_TOKEN_NAME),
            ManagedBuffer::from(JWLMEX_TOKEN_TICKER),
            DEFAULT_NUM_DECIMALS,
            None,
        );
    }

    #[only_owner]
    #[payable("EGLD")]
    #[endpoint(registerSjwlmexToken)]
    fn register_sjwlmex_token(&self) {
        let payment_amount = self.call_value().egld_value();
        self.sjwlmex_token().issue_and_set_all_roles(
            payment_amount,
            ManagedBuffer::from(SJWLMEX_TOKEN_NAME),
            ManagedBuffer::from(SJWLMEX_TOKEN_TICKER),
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
        let mut fee_collector_id = 0;
        for (address, fee_percent) in items.into_iter().map(|v| v.into_tuple()) {
            self.fee_percent(fee_collector_id).set(fee_percent);
            self.fee_collector(fee_collector_id).set(&address);
            percent_sum += fee_percent;

            fee_collector_id += 1;
        }
        require!(
            percent_sum <= MAX_PERCENTAGE,
            "Sum of fee percents cannot exceed 100%"
        );
    }

    /// Endpoint that allows the owner or a trustworthy admin address to add a new farm
    #[endpoint(addFarms)]
    fn add_farms(
        &self,
        farm_address: ManagedAddress,   // farm
        pair_address: ManagedAddress,   // swap pool
        min_deposit_base_token: TokenIdentifier,
        min_deposit_base_amount: BigUint,
    ) {
        self.require_caller_has_owner_or_admin_permissions();

        let farm_state_mapper = self.farm_state(&farm_address);
        require!(farm_state_mapper.is_empty(), ERROR_FARM_ALREADY_DEFINED);
        self.require_sc_address(&farm_address);

        let farm_state = FarmState {
            farm_staked_value: BigUint::zero(),
            farm_token_nonce: 0u64,
            reward_token_nonce: 0u64,
            farm_unstaked_value: BigUint::zero(),
            reward_reserve: BigUint::zero(),
            farm_rps: BigUint::zero(),
        };
        farm_state_mapper.set(farm_state);
        self.pair_address(&farm_address).set(pair_address);
        self.min_deposit_base_token(&farm_address).set(&min_deposit_base_token);
        self.min_deposit_base_amount(&farm_address).set(&min_deposit_base_amount);
        self.farm_addresses().insert(farm_address);
    }

    /// Endpoint that allows the owner or a trustworthy admin address to remove a farm, if no funds were deposited
    /// It can be updated to have a more enforcing approach, by properly sending the funds back to the users, before removing the farm
    #[endpoint(removeFarms)]
    fn remove_farms(&self, farms: MultiValueEncoded<ManagedAddress>) {
        self.require_caller_has_owner_or_admin_permissions();

        for farm in farms {
            let farm_state_mapper = self.farm_state(&farm);
            require!(!farm_state_mapper.is_empty(), ERROR_FARM_DOES_NOT_EXIST);
            let farm_state = farm_state_mapper.get();
            require!(farm_state.farm_staked_value == 0, ERROR_FARM_HAS_FUNDS);
            farm_state_mapper.clear();
            self.farm_addresses().swap_remove(&farm);
        }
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

    //
    fn get_token_attributes<T: TopDecode>(
        &self,
        token_id: &TokenIdentifier,
        token_nonce: u64,
    ) -> T {
        let token_info = self.blockchain().get_esdt_token_data(
            &self.blockchain().get_sc_address(),
            token_id,
            token_nonce,
        );

        token_info.decode_attributes()
    }

    #[view(getFarmState)]
    fn get_farm_state(&self, farm_address: &ManagedAddress) -> FarmState<Self::Api> {
        let farm_state_mapper = self.farm_state(farm_address);
        require!(!farm_state_mapper.is_empty(), "Farm does not exist");
        farm_state_mapper.get()
    }

    #[view(getFarmingTokenId)]
    fn get_farming_token(&self, farm_address: &ManagedAddress) -> TokenIdentifier {
        let farming_token_id = self.farming_token_id().get_from_address(farm_address);
        self.require_valid_token_id(&farming_token_id);
        farming_token_id
    }

    #[view(getFarmTokenId)]
    fn get_farm_token(&self, farm_address: &ManagedAddress) -> TokenIdentifier {
        let farm_token_id = self.farm_token_id().get_from_address(farm_address);
        self.require_valid_token_id(&farm_token_id);
        farm_token_id
    }

    /// We use the division_safety_constant mapper as a way to access the value from each particular farm
    /// Because we do not actually save in the storage a certain value for each farm
    /// We should not have any performance penalty, as we read from the storage only once
    #[view(getDivisionSafetyConstant)]
    fn get_division_safety_constant(&self, farm_address: &ManagedAddress) -> BigUint {
        let division_safety_constant = self
            .division_safety_constant()
            .get_from_address(farm_address);
        require!(division_safety_constant > 0, ERROR_DIVISION_CONSTANT_VALUE);
        division_safety_constant
    }

    // We use the minimum_farming_epochs variable from the Farm SC, to have a clear alignment with the farm penalty period
    #[view(getMinimumFarmingEpoch)]
    fn get_minimum_farming_epochs(&self, farm_address: &ManagedAddress) -> Epoch {
        self.minimum_farming_epochs().get_from_address(farm_address)
    }

    // for read
    #[storage_mapper("farm_token_id")]
    fn farm_token_id(&self) -> SingleValueMapper<TokenIdentifier>;

    #[storage_mapper("farming_token_id")]
    fn farming_token_id(&self) -> SingleValueMapper<TokenIdentifier>;

    #[storage_mapper("division_safety_constant")]
    fn division_safety_constant(&self) -> SingleValueMapper<BigUint>;

    #[storage_mapper("minimum_farming_epochs")]
    fn minimum_farming_epochs(&self) -> SingleValueMapper<Epoch>;

    #[storage_mapper("lpFarmAddress")]
    fn lp_farm_address(&self) -> SingleValueMapper<ManagedAddress>;

    // storages
    #[view(getWrappedFarmTokenId)]
    #[storage_mapper("wrappedFarmTokenId")]
    fn wrapped_farm_token(&self) -> NonFungibleTokenMapper;

    #[view(getUnstakeFarmTokenId)]
    #[storage_mapper("unstakeFarmTokenId")]
    fn unstake_farm_token(&self) -> NonFungibleTokenMapper;

    #[view(getJwlmexTokenId)]
    #[storage_mapper("jwlmex_token")]
    fn jwlmex_token(&self) -> FungibleTokenMapper;

    #[view(getSjwlmexTokenId)]
    #[storage_mapper("sjwlmex_token")]
    fn sjwlmex_token(&self) -> FungibleTokenMapper;

    //
    #[view(getFeePercents)]
    #[storage_mapper("fee_percent")]
    fn fee_percent(&self, id: usize) -> SingleValueMapper<u64>;

    #[view(getFeeCollectors)]
    #[storage_mapper("fee_collector")]
    fn fee_collector(&self, id: usize) -> SingleValueMapper<ManagedAddress>;

    //
    #[storage_mapper("farmState")]
    fn farm_state(&self, farm_address: &ManagedAddress) -> SingleValueMapper<FarmState<Self::Api>>;

    #[storage_mapper("pair_address")]
    fn pair_address(&self, farm_address: &ManagedAddress) -> SingleValueMapper<ManagedAddress>;

    #[storage_mapper("pending_first_token_amount")]
    fn pending_first_token_amount(&self, farm_address: &ManagedAddress) -> SingleValueMapper<BigUint>;

    #[storage_mapper("pending_second_token_amount")]
    fn pending_second_token_amount(&self, farm_address: &ManagedAddress) -> SingleValueMapper<BigUint>;

    #[storage_mapper("min_deposit_base_token")]
    fn min_deposit_base_token(&self, farm_address: &ManagedAddress) -> SingleValueMapper<TokenIdentifier>;

    #[storage_mapper("min_deposit_base_amount")]
    fn min_deposit_base_amount(&self, farm_address: &ManagedAddress) -> SingleValueMapper<BigUint>;

    #[view(getFarmAddresses)]
    #[storage_mapper("farm_addresses")]
    fn farm_addresses(&self) -> UnorderedSetMapper<ManagedAddress>;

    #[view(getLockedXmexReserve)]
    #[storage_mapper("locked_xmex_reserve")]
    fn locked_xmex_reserve(&self) -> SingleValueMapper<BigUint>;

    #[view(getJwlmexSupply)]
    #[storage_mapper("jwlmex_supply")]
    fn jwlmex_supply(&self) -> SingleValueMapper<BigUint>;

    //
    #[view(getJwlmexPoolReserve)]
    #[storage_mapper("jwlmex_pool_reserve")]
    fn jwlmex_pool_reserve(&self) -> SingleValueMapper<BigUint>;

    #[view(getSjwlmexPoolReserve)]
    #[storage_mapper("sjwlmex_pool_reserve")]
    fn sjwlmex_pool_reserve(&self) -> SingleValueMapper<BigUint>;
}
