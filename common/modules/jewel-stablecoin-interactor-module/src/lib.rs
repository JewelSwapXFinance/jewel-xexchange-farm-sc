#![no_std]

multiversx_sc::imports!();

mod jewel_stablecoin_interactor_proxy {
    #[multiversx_sc::proxy]
    pub trait JewelStablecoinInteractorProxy {
        #[endpoint(flashMintJwlusd)]
        fn flash_mint_jwlusd(&self, mint_amount: BigUint) -> EsdtTokenPayment;

        #[payable("*")]
        #[endpoint(flashBurnJwlusd)]
        fn flash_burn_jwlusd(&self);

        #[view(getJwlusdTokenId)]
        fn get_jwlusd_token_id(&self) -> TokenIdentifier;
    }
}

#[multiversx_sc::module]
pub trait JewelStablecoinInteractorModule
{
    #[proxy]
    fn jewel_stablecoin_contract(&self, sc_address: ManagedAddress) -> jewel_stablecoin_interactor_proxy::Proxy<Self::Api>;

    fn jsc_flash_mint_jwlusd(&self, sc_address: &ManagedAddress, mint_amount: &BigUint) -> EsdtTokenPayment {
        self.jewel_stablecoin_contract(sc_address.clone())
            .flash_mint_jwlusd(mint_amount)
            .execute_on_dest_context()
    }

    fn jsc_flash_burn_jwlusd(&self, sc_address: &ManagedAddress, payment_in: &EsdtTokenPayment) {
        self.jewel_stablecoin_contract(sc_address.clone())
            .flash_burn_jwlusd()
            .with_esdt_transfer(payment_in.clone())
            .execute_on_dest_context()
    }

    fn jsc_get_jwlusd_token_id(&self, sc_address: &ManagedAddress) -> TokenIdentifier {
        self.jewel_stablecoin_contract(sc_address.clone())
            .get_jwlusd_token_id()
            .execute_on_dest_context()
    }
}
