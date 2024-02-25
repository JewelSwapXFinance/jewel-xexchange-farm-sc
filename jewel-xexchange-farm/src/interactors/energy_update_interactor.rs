multiversx_sc::imports!();

mod energy_update_proxy {
    use super::*;
    
    #[multiversx_sc::proxy]
    pub trait EnergyUpdateProxy {
        #[endpoint(updateFarmsEnergyForUser)]
        fn update_farms_energy_for_user(
            &self,
            user: ManagedAddress,
            farm_addresses: MultiValueEncoded<ManagedAddress>,
        );
    }
}

#[multiversx_sc::module]
pub trait EnergyUpdateInteractorModule:
    crate::storage::StorageModule
    + permissions_module::PermissionsModule
    + state_module::StateModule
    + send_tokens_module::SendTokensModule
{
    #[endpoint(updateFarmsEnergy)]
    fn update_farms_energy(&self) {
        self.require_active();
        
        let energy_update_sc_address = self.energy_update_sc_address().get();

        let user = self.blockchain().get_sc_address();
        let farm_addresses = self.farm_addresses().iter().collect::<MultiValueEncoded<ManagedAddress>>();
        self.energy_update_proxy(energy_update_sc_address)
            .update_farms_energy_for_user(user, farm_addresses)
            .execute_on_dest_context()
    }

    //
    #[proxy]
    fn energy_update_proxy(
        &self,
        sc_address: ManagedAddress,
    ) -> energy_update_proxy::Proxy<Self::Api>;
}
