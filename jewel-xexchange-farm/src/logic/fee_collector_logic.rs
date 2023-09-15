multiversx_sc::imports!();

use crate::{constants::FEE_TREASURY_ID, contexts::common::PaymentsVec};

mod fee_collector_proxy {
    use super::*;

    #[multiversx_sc::proxy]
    pub trait FeeCollectorProxy {
        #[endpoint(claimRewards)]
        fn claim_rewards(
            &self,
            opt_original_caller: OptionalValue<ManagedAddress>,
        ) -> PaymentsVec<Self::Api>;
    }
}

#[multiversx_sc::module]
pub trait FeesCollectorLogicModule:
    permissions_module::PermissionsModule
    + state_module::StateModule
    + utils_module::UtilsModule
    + send_tokens_module::SendTokensModule
    + multiversx_sc_modules::default_issue_callbacks::DefaultIssueCallbacksModule
    + crate::jxf_config::JxfConfigModule
    + crate::interactors::energy_query_interactor::EnergyQueryInteractorModule
    + crate::interactors::locked_token_interactor::LockedTokenInteractorModule
    + crate::interactors::energy_update_interactor::EnergyUpdateInteractorModule
    + crate::logic::locked_token_logic::LockedTokenLogicModule
{
    #[endpoint(claimFeesCollectorRewards)]
    fn claim_fees_collector_rewards(&self) -> ManagedVec<EsdtTokenPayment> {
        let mut rewards = self.call_fees_collector_claim();
        let rewards_len = rewards.len();
        if rewards_len == 0 {
            return rewards;
        }

        let locked_token_id = self.get_locked_token_id();
        // locked token rewards, if any, are always in the last position
        let last_payment = rewards.get(rewards_len - 1);
        if last_payment.token_identifier == locked_token_id {
            let jwlmex_payment = self.do_mint_jwlmex(last_payment);
            rewards.remove(rewards_len - 1);
            rewards.push(jwlmex_payment);
        }

        self.send_multiple_tokens_if_not_zero(
            &self.fee_address(FEE_TREASURY_ID).get(),
            &rewards
        );

        rewards
    }

    fn call_fees_collector_claim(&self) -> PaymentsVec<Self::Api> {
        let sc_address = self.fees_collector_sc_address().get();
        self.fees_collector_contract(sc_address)
            .claim_rewards(OptionalValue::<ManagedAddress>::None)
            .execute_on_dest_context()
    }

    #[proxy]
    fn fees_collector_contract(&self, sc_address: ManagedAddress) -> fee_collector_proxy::Proxy<Self::Api>;

    #[storage_mapper("feesCollectorScAddress")]
    fn fees_collector_sc_address(&self) -> SingleValueMapper<ManagedAddress>;
}
