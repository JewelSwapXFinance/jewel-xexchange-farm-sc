multiversx_sc::imports!();

mod token_unstake_proxy {
    use super::*;
    
    #[multiversx_sc::proxy]
    pub trait TokenUnstakeProxy {
        #[endpoint(claimUnlockedTokens)]
        fn claim_unlocked_tokens(&self) -> MultiValueEncoded<EsdtTokenPayment>;
    }
}

#[multiversx_sc::module]
pub trait TokenUnstakeInteractorModule:
    crate::storage::StorageModule
    + permissions_module::PermissionsModule
    + state_module::StateModule
    + send_tokens_module::SendTokensModule
{
    #[endpoint(claimUnlockedTokensEndpoint)]
    fn claim_unlocked_tokens_endpoint(&self) {
        self.require_active();
        
    }

    //
    #[proxy]
    fn token_unstake_proxy(
        &self,
        sc_address: ManagedAddress,
    ) -> token_unstake_proxy::Proxy<Self::Api>;
}
