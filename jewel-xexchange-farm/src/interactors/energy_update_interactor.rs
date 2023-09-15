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
    crate::jxf_config::JxfConfigModule
    + permissions_module::PermissionsModule
    + state_module::StateModule
    + utils_module::UtilsModule
{
    fn update_farms_energy(&self) {
        let energy_update_sc_address = self.energy_update_sc_address().get();

        let user = self.blockchain().get_sc_address();
        let farm_addresses = self.farm_addresses().iter().collect::<MultiValueEncoded<ManagedAddress>>();
        let _: IgnoreValue = self.energy_update_proxy(energy_update_sc_address)
            .update_farms_energy_for_user(user, farm_addresses)
            .execute_on_dest_context();
    }

    //
    #[proxy]
    fn energy_update_proxy(
        &self,
        sc_address: ManagedAddress,
    ) -> energy_update_proxy::Proxy<Self::Api>;
}
