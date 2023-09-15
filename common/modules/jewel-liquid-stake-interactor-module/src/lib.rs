#![no_std]

multiversx_sc::imports!();

mod jewel_liquid_stake_interactor_proxy {
    #[multiversx_sc::proxy]
    pub trait JewelLiquidStakeInteractorProxy {
        #[endpoint(flashMintJwlegld)]
        fn flash_mint_jwlegld(&self, mint_amount: BigUint) -> EsdtTokenPayment;

        #[payable("*")]
        #[endpoint(flashBurnJwlegld)]
        fn flash_burn_jwlegld(&self);

        #[view(getJwlegldTokenId)]
        fn get_jwlegld_token_id(&self) -> TokenIdentifier;

        #[view(getEquivalent)]
        fn get_equivalent(
            &self,
            token_in: &TokenIdentifier,
            amount_in: &BigUint,
        ) -> BigUint;
    }
}

#[multiversx_sc::module]
pub trait JewelLiquidStakeInteractorModule
{
    #[proxy]
    fn jewel_liquid_stake_contract(&self, sc_address: ManagedAddress) -> jewel_liquid_stake_interactor_proxy::Proxy<Self::Api>;

    fn jls_flash_mint_jwlegld(&self, sc_address: &ManagedAddress, mint_amount: &BigUint) -> EsdtTokenPayment {
        self.jewel_liquid_stake_contract(sc_address.clone())
            .flash_mint_jwlegld(mint_amount)
            .execute_on_dest_context()
    }

    fn jls_flash_burn_jwlegld(&self, sc_address: &ManagedAddress, payment_in: &EsdtTokenPayment) {
        self.jewel_liquid_stake_contract(sc_address.clone())
            .flash_burn_jwlegld()
            .with_esdt_transfer(payment_in.clone())
            .execute_on_dest_context()
    }

    fn jls_get_jwlegld_token_id(&self, sc_address: &ManagedAddress) -> TokenIdentifier {
        self.jewel_liquid_stake_contract(sc_address.clone())
            .get_jwlegld_token_id()
            .execute_on_dest_context()
    }

    fn jls_get_equivalent(
        &self,
        sc_address: &ManagedAddress,
        token_in: &TokenIdentifier,
        amount_in: &BigUint,
    ) -> BigUint {
        self.jewel_liquid_stake_contract(sc_address.clone())
            .get_equivalent(token_in, amount_in)
            .execute_on_dest_context()
    }
}
