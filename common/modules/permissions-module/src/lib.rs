#![no_std]

multiversx_sc::imports!();

use common_errors::ERROR_PERMISSION_DENIED;

#[multiversx_sc::module]
pub trait PermissionsModule {
    #[only_owner]
    #[endpoint(addAdmins)]
    fn add_admins_endpoint(&self, addresses: MultiValueEncoded<ManagedAddress>) {
        for address in addresses.into_iter() {
            self.admins().insert(address);
        }
    }
    
    #[only_owner]
    #[endpoint(removeAdmins)]
    fn remove_admins_endpoint(&self, addresses: MultiValueEncoded<ManagedAddress>) {
        for address in addresses.into_iter() {
            self.admins().swap_remove(&address);
        }
    }
    
    #[inline]
    fn require_caller_has_owner_or_admin_permissions(&self) {
        let caller = self.blockchain().get_caller();
        require!(
            self.is_owner(&caller) || self.is_admin(&caller),
            ERROR_PERMISSION_DENIED
        );
    }
    
    #[view(isOwner)]
    fn is_owner(&self, address: &ManagedAddress) -> bool {
        *address == self.blockchain().get_owner_address()
    }
    
    #[view(isAdmin)]
    fn is_admin(&self, address: &ManagedAddress) -> bool {
        self.admins().contains(address)
    }
    
    #[view(isOwnerOrAdmin)]
    fn is_owner_or_admin(&self, address: &ManagedAddress) -> bool {
        self.is_owner(address) || self.is_admin(address)
    }

    #[view(getOwnersAndAdmins)]
    fn get_owners_and_admins(&self) -> ManagedVec<ManagedAddress> {
        let mut addrs = ManagedVec::from_single_item(self.blockchain().get_owner_address());
        for admin in self.admins().iter() {
            addrs.push(admin);
        }
        addrs
    }

    #[view(getAdmins)]
    #[storage_mapper("admins")]
    fn admins(&self) -> UnorderedSetMapper<ManagedAddress>;
}
