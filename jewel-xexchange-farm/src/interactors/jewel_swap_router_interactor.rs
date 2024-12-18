multiversx_sc::imports!();

mod jewel_swap_router_interactor_proxy {
    #[multiversx_sc::proxy]
    pub trait JewelSwapRouterInteractorProxy {
        #[payable("*")]
        #[endpoint]
        fn swap(&self, token_out: TokenIdentifier) -> EsdtTokenPayment;

        #[view(getAmountOut)]
        fn get_amount_out(&self, token_in: TokenIdentifier, token_out: TokenIdentifier, amount_in: BigUint,) -> BigUint;

        #[view(getAmountIn)]
        fn get_amount_in(&self, token_in: TokenIdentifier, token_out: TokenIdentifier, amount_out: BigUint,) -> BigUint;

        #[view(isValidSwapRoute)]
        fn is_valid_swap_route(&self, token_in: TokenIdentifier, token_out: TokenIdentifier) -> bool;
    }
}

#[multiversx_sc::module]
pub trait JewelSwapRouterInteractorModule:
    crate::storage::StorageModule
{
    #[proxy]
    fn jewel_swap_router_contract(&self, sc_address: ManagedAddress) -> jewel_swap_router_interactor_proxy::Proxy<Self::Api>;

    fn jsr_swap(
        &self,
        token_in: &TokenIdentifier,
        token_out: &TokenIdentifier,
        amount_in: &BigUint,
    ) -> EsdtTokenPayment {
        self.jewel_swap_router_contract(self.jewel_swap_router_address().get())
            .swap(token_out.clone())
            .with_esdt_transfer(EsdtTokenPayment::new(token_in.clone(), 0, amount_in.clone()))
            .execute_on_dest_context()
    }

    fn jsr_get_amount_out(
        &self,
        token_in: &TokenIdentifier,
        token_out: &TokenIdentifier,
        amount_in: &BigUint,
    ) -> BigUint {
        self.jewel_swap_router_contract(self.jewel_swap_router_address().get())
            .get_amount_out(token_in.clone(), token_out.clone(), amount_in.clone())
            .execute_on_dest_context()
    }

    fn jsr_get_amount_in(
        &self,
        token_in: &TokenIdentifier,
        token_out: &TokenIdentifier,
        amount_out: &BigUint,
    ) -> BigUint {
        self.jewel_swap_router_contract(self.jewel_swap_router_address().get())
            .get_amount_in(token_in.clone(), token_out.clone(), amount_out.clone())
            .execute_on_dest_context()
    }

    fn jsr_is_valid_swap_route(
        &self,
        token_in: &TokenIdentifier,
        token_out: &TokenIdentifier,
    ) -> bool {
        self.jewel_swap_router_contract(self.jewel_swap_router_address().get())
            .is_valid_swap_route(token_in.clone(), token_out.clone())
            .execute_on_dest_context()
    }
}
