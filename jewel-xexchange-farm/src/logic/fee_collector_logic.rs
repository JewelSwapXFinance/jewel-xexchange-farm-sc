multiversx_sc::imports!();

use common_structs::PaymentsVec;

use crate::constants::FEE_TREASURY_ID;

#[multiversx_sc::module]
pub trait FeesCollectorLogicModule:
    utils::UtilsModule
    + token_send::TokenSendModule
    + permissions_module::PermissionsModule
    + energy_query::EnergyQueryModule
    + multiversx_sc_modules::default_issue_callbacks::DefaultIssueCallbacksModule
    + crate::jxf_config::JxfConfigModule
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
            &self.fee_collector(FEE_TREASURY_ID).get(),
            &rewards
        );

        rewards
    }

    fn call_fees_collector_claim(&self) -> PaymentsVec<Self::Api> {
        let sc_address = self.fees_collector_sc_address().get();
        self.fees_collector_proxy(sc_address)
            .claim_rewards(OptionalValue::<ManagedAddress>::None)
            .execute_on_dest_context()
    }

    #[proxy]
    fn fees_collector_proxy(&self, sc_address: ManagedAddress) -> fees_collector::Proxy<Self::Api>;

    #[storage_mapper("feesCollectorScAddress")]
    fn fees_collector_sc_address(&self) -> SingleValueMapper<ManagedAddress>;
}
