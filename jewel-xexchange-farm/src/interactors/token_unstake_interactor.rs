multiversx_sc::imports!();
multiversx_sc::derive_imports!();

#[derive(
    ManagedVecItem,
    TopEncode,
    TopDecode,
    NestedEncode,
    NestedDecode,
    TypeAbi,
    Clone,
    PartialEq,
    Debug,
)]
pub struct UnstakePair<M: ManagedTypeApi> {
    pub unlock_epoch: u64,
    pub locked_tokens: EsdtTokenPayment<M>,
    pub unlocked_tokens: EsdtTokenPayment<M>,
}

mod token_unstake_proxy {
    use super::*;
    
    #[multiversx_sc::proxy]
    pub trait TokenUnstakeProxy {
        #[endpoint(claimUnlockedTokens)]
        fn claim_unlocked_tokens(&self) -> MultiValueEncoded<EsdtTokenPayment>;

        #[view(getUnlockedTokensForUser)]
        fn unlocked_tokens_for_user(
            &self,
            address: &ManagedAddress,
        ) -> ManagedVec<UnstakePair<Self::Api>>;
    }
}

#[multiversx_sc::module]
pub trait TokenUnstakeInteractorModule:
    crate::storage::StorageModule
    + permissions_module::PermissionsModule
    + state_module::StateModule
    + send_tokens_module::SendTokensModule
{
    fn claim_unlocked_tokens_endpoint(&self) -> MultiValueEncoded<EsdtTokenPayment> {
        let token_unstake_sc_address = self.token_unstake_sc_address().get();
        self.token_unstake_proxy(token_unstake_sc_address)
            .claim_unlocked_tokens()
            .execute_on_dest_context()
    }

    #[view(getUnlockedTokens)]
    fn get_unlocked_tokens(&self) -> ManagedVec<UnstakePair<Self::Api>> {
        let token_unstake_sc_address = self.token_unstake_sc_address().get();
        self.token_unstake_proxy(token_unstake_sc_address)
            .unlocked_tokens_for_user(self.blockchain().get_sc_address())
            .execute_on_dest_context()
    }

    //
    #[proxy]
    fn token_unstake_proxy(
        &self,
        sc_address: ManagedAddress,
    ) -> token_unstake_proxy::Proxy<Self::Api>;
}
