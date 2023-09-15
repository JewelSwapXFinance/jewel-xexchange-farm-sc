#![no_std]

multiversx_sc::imports!();

mod jewel_lend_interactor_proxy {
    #[multiversx_sc::proxy]
    pub trait JewelLendInteractorProxy {
        #[view(getEquivalent)]
        fn get_equivalent(
            &self,
            token_id: &TokenIdentifier,
            token_amount: &BigUint,
        ) -> BigUint;
    }
}

#[multiversx_sc::module]
pub trait JewelLendInteractorModule
{
    #[proxy]
    fn jewel_lend_contract(&self, sc_address: ManagedAddress) -> jewel_lend_interactor_proxy::Proxy<Self::Api>;

    fn jl_get_equivalent(
        &self,
        sc_address: &ManagedAddress,
        token_in: &TokenIdentifier,
        amount_in: &BigUint,
    ) -> BigUint {
        self.jewel_lend_contract(sc_address.clone())
            .get_equivalent(token_in, amount_in)
            .execute_on_dest_context()
    }
}
