#![no_std]

multiversx_sc::imports!();
multiversx_sc::derive_imports!();

use common_errors::*;
use common_types::State;

#[multiversx_sc::module]
pub trait StateModule:
    permissions_module::PermissionsModule
{
    #[endpoint(setActive)]
    fn set_active_endpoint(&self) {
        self.require_caller_has_owner_or_admin_permissions();
        self.state().set(State::Active);
    }
    
    #[endpoint(setInactive)]
    fn set_inactive_endpoint(&self) {
        self.require_caller_has_owner_or_admin_permissions();
        self.state().set(State::Inactive);
    }

    #[inline]
    fn require_active(&self) {
        require!(
            self.state().get() == State::Active,
            ERROR_NOT_ACTIVE
        );
    }
    
    #[inline]
    fn require_inactive(&self) {
        require!(
            self.state().get() == State::Inactive,
            ERROR_NOT_INACTIVE
        );
    }

    //
    #[view(getState)]
    #[storage_mapper("state")]
    fn state(&self) -> SingleValueMapper<State>;
}
