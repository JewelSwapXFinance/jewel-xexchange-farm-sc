multiversx_sc::imports!();

use crate::contexts::common::PaymentsVec;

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
pub trait FeeCollectorInteractorModule:
    crate::storage::StorageModule
{
    fn call_fees_collector_claim(&self) -> PaymentsVec<Self::Api> {
        self.fees_collector_contract(self.fees_collector_sc_address().get())
            .claim_rewards(OptionalValue::<ManagedAddress>::None)
            .execute_on_dest_context()
    }

    #[proxy]
    fn fees_collector_contract(&self, sc_address: ManagedAddress) -> fee_collector_proxy::Proxy<Self::Api>;
}
