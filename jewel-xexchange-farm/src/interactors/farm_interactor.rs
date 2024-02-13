multiversx_sc::imports!();

pub type DoubleMultiPayment<M> = MultiValue2<EsdtTokenPayment<M>, EsdtTokenPayment<M>>;
pub type ClaimRewardsResultType<M> = DoubleMultiPayment<M>;
pub type EnterFarmResultType<M> = DoubleMultiPayment<M>;
pub type ExitFarmWithPartialPosResultType<M> = MultiValue3<EsdtTokenPayment<M>, EsdtTokenPayment<M>, EsdtTokenPayment<M>>;

use crate::{common::Epoch, contexts::common::{FarmState, FarmTokenAttributes, PaymentsVec}, errors::ERROR_DIVISION_CONSTANT_VALUE};

mod xexchange_farm_proxy {
    use super::*;

    #[multiversx_sc::proxy]
    pub trait XexchangeFarmProxy {
        #[view(getFarmTokenId)]
        #[storage_mapper("farm_token_id")]
        fn farm_token(&self) -> NonFungibleTokenMapper;

        #[view(getFarmTokenSupply)]
        #[storage_mapper("farm_token_supply")]
        fn farm_token_supply(&self) -> SingleValueMapper<BigUint>;

        #[view(calculateRewardsForGivenPosition)]
        fn calculate_rewards_for_given_position(
            &self,
            user: ManagedAddress,
            farm_token_amount: BigUint,
            attributes: FarmTokenAttributes<Self::Api>,
        ) -> BigUint;
    }
}

mod farm_with_locked_rewards_proxy {
    use super::*;

    #[multiversx_sc::proxy]
    pub trait FarmWithLockedRewardsProxy {
        #[payable("*")]
        #[endpoint(enterFarm)]
        fn enter_farm_endpoint(
            &self,
            opt_orig_caller: OptionalValue<ManagedAddress>,
        ) -> EnterFarmResultType<Self::Api>;

        #[payable("*")]
        #[endpoint(claimRewards)]
        fn claim_rewards_endpoint(
            &self,
            opt_orig_caller: OptionalValue<ManagedAddress>,
        ) -> ClaimRewardsResultType<Self::Api>;

        #[payable("*")]
        #[endpoint(exitFarm)]
        fn exit_farm_endpoint(
            &self,
            exit_amount: BigUint,
            opt_orig_caller: OptionalValue<ManagedAddress>,
        ) -> ExitFarmWithPartialPosResultType<Self::Api>;
    }
}


#[multiversx_sc::module]
pub trait FarmInteractorModule:
    // utils::UtilsModule
    // + permissions_module::PermissionsModule
    // + energy_query::EnergyQueryModule
    permissions_module::PermissionsModule
    + state_module::StateModule
    + crate::utils::UtilsModule
    + multiversx_sc_modules::default_issue_callbacks::DefaultIssueCallbacksModule
    + crate::storage::StorageModule
    + crate::interactors::energy_query_interactor::EnergyQueryInteractorModule
    + crate::interactors::locked_token_interactor::LockedTokenInteractorModule
{
    fn call_enter_farm(
        &self,
        farm_address: ManagedAddress,
        farming_tokens: PaymentsVec<Self::Api>,
    ) -> EnterFarmResultType<Self::Api> {
        self.farm_with_locked_rewards_proxy(farm_address)
            .enter_farm_endpoint(OptionalValue::<ManagedAddress>::None)
            .with_multi_token_transfer(farming_tokens)
            .execute_on_dest_context()
    }

    fn call_exit_farm(
        &self,
        farm_address: ManagedAddress,
        farm_tokens: EsdtTokenPayment,
    ) -> ExitFarmWithPartialPosResultType<Self::Api> {
        self.farm_with_locked_rewards_proxy(farm_address)
            .exit_farm_endpoint(
                farm_tokens.amount.clone(),
                OptionalValue::<ManagedAddress>::None,
            )
            .with_esdt_transfer(farm_tokens)
            .execute_on_dest_context()
    }

    fn call_farm_claim(
        &self,
        farm_addr: ManagedAddress,
        farm_token: EsdtTokenPayment,
    ) -> ClaimRewardsResultType<Self::Api> {
        self.farm_with_locked_rewards_proxy(farm_addr)
            .claim_rewards_endpoint(OptionalValue::<ManagedAddress>::None)
            .with_esdt_transfer(farm_token)
            .execute_on_dest_context()
    }

    fn claim_and_update_farm_state(
        &self,
        farm_address: &ManagedAddress,
        farm_state_mapper: &mut SingleValueMapper<FarmState<Self::Api>>,
    ) {
        if farm_state_mapper.is_empty() {
            return;
        }
        let farm_state = farm_state_mapper.get();
        if farm_state.farm_staked_value == 0 {
            return;
        }

        let division_safety_constant = self.get_division_safety_constant(farm_address);
        let farm_token_id = self.get_farm_token(farm_address);
        let current_farm_position = EsdtTokenPayment::new(
            farm_token_id,
            farm_state.farm_token_nonce,
            farm_state.farm_staked_value.clone(),
        );
        let claim_rewards_result =
            self.call_farm_claim(farm_address.clone(), current_farm_position);
        let (new_farm_token, farm_rewards) = claim_rewards_result.into_tuple();

        self.update_farm_after_claim(
            &farm_state,
            farm_state_mapper,
            &new_farm_token,
            farm_rewards,
            &division_safety_constant,
        );
    }

    fn update_farm_after_claim(
        &self,
        initial_farm_state: &FarmState<Self::Api>,
        farm_state_mapper: &mut SingleValueMapper<FarmState<Self::Api>>,
        new_farm_token: &EsdtTokenPayment,
        farm_rewards: EsdtTokenPayment,
        division_safety_constant: &BigUint,
    ) {
        let mut farm_state = farm_state_mapper.get();

        farm_state.farm_staked_value = new_farm_token.amount.clone();
        farm_state.farm_token_nonce = new_farm_token.token_nonce;

        if farm_rewards.amount == 0 {
            farm_state_mapper.set(farm_state);
            return;
        }

        let rps_increase = self.compute_farm_rps_increase(
            &farm_rewards.amount,
            &new_farm_token.amount,
            division_safety_constant,
        );
        let new_rewards = if initial_farm_state.reward_reserve > 0 {
            let mut reward_payments = ManagedVec::new();
            let current_rewards = EsdtTokenPayment::new(
                farm_rewards.token_identifier.clone(),
                initial_farm_state.reward_token_nonce,
                initial_farm_state.reward_reserve.clone(),
            );
            reward_payments.push(farm_rewards);
            reward_payments.push(current_rewards);
            self.merge_locked_tokens(reward_payments)
        } else {
            farm_rewards
        };

        farm_state.reward_token_nonce = new_rewards.token_nonce;
        farm_state.reward_reserve = new_rewards.amount;

        farm_state.farm_rps += rps_increase;
        farm_state_mapper.set(farm_state);
    }

    fn compute_farm_rps_increase(
        &self,
        reward: &BigUint,
        total_farm_amount: &BigUint,
        division_safety_constant: &BigUint,
    ) -> BigUint {
        if total_farm_amount != &0u64 {
            (reward * division_safety_constant) / total_farm_amount
        } else {
            BigUint::zero()
        }
    }

    #[proxy]
    fn farm_with_locked_rewards_proxy(&self, sc_address: ManagedAddress) -> farm_with_locked_rewards_proxy::Proxy<Self::Api>;

    /////////////////////////////////////////////////////////////////////////////////////////////////
    
    #[view(getFarmTokenId)]
    fn get_farm_token(&self, farm_address: &ManagedAddress) -> TokenIdentifier {
        let farm_token_id = self.xexchange_farm_contract(farm_address.clone())
            .farm_token()
            .execute_on_dest_context();
        self.require_valid_token_id(&farm_token_id);
        farm_token_id
    }

    #[view(getFarmingTokenId)]
    fn get_farming_token(&self, farm_address: &ManagedAddress) -> TokenIdentifier {
        let farming_token_id = self.read_raw_storage(
            farm_address,
            ManagedBuffer::new_from_bytes(b"farming_token_id")
        );
        self.require_valid_token_id(&farming_token_id);
        farming_token_id
    }

    fn calculate_rewards_for_given_position(
        &self,
        farm_address: &ManagedAddress,
        user: ManagedAddress,
        farm_token_amount: BigUint,
        attributes: FarmTokenAttributes<Self::Api>,
    ) -> BigUint {
        self.xexchange_farm_contract(farm_address.clone())
            .calculate_rewards_for_given_position(user, farm_token_amount, attributes)
            .execute_on_dest_context()
    }

    #[view(getFarmState)]
    fn get_farm_state(&self, farm_address: &ManagedAddress) -> FarmState<Self::Api> {
        let farm_state_mapper = self.farm_state(farm_address);
        require!(!farm_state_mapper.is_empty(), "Farm does not exist");
        farm_state_mapper.get()
    }

    /// We use the division_safety_constant mapper as a way to access the value from each particular farm
    /// Because we do not actually save in the storage a certain value for each farm
    /// We should not have any performance penalty, as we read from the storage only once
    #[view(getDivisionSafetyConstant)]
    fn get_division_safety_constant(&self, farm_address: &ManagedAddress) -> BigUint {
        let division_safety_constant = self.read_raw_storage(
            farm_address,
            ManagedBuffer::new_from_bytes(b"division_safety_constant")
        );
        require!(division_safety_constant > 0, ERROR_DIVISION_CONSTANT_VALUE);
        division_safety_constant
    }

    // We use the minimum_farming_epochs variable from the Farm SC, to have a clear alignment with the farm penalty period
    #[view(getMinimumFarmingEpoch)]
    fn get_minimum_farming_epochs(&self, farm_address: &ManagedAddress) -> Epoch {
        self.read_raw_storage(
            farm_address,
            ManagedBuffer::new_from_bytes(b"minimum_farming_epochs")
        )
    }

    #[proxy]
    fn xexchange_farm_contract(&self, sc_address: ManagedAddress) -> xexchange_farm_proxy::Proxy<Self::Api>;
}
