multiversx_sc::imports!();

#[multiversx_sc::module]
pub trait UtilsModule
{
    fn require_valid_token_id(&self, token_id: &TokenIdentifier) {
        require!(token_id.is_valid_esdt_identifier(), "Invalid token ID");
    }

    fn require_sc_address(&self, address: &ManagedAddress) {
        require!(
            !address.is_zero() && self.blockchain().is_smart_contract(address),
            "Invalid SC address"
        );
    }

    fn read_raw_storage<T: TopDecode>(&self, sc_address: &ManagedAddress, key: ManagedBuffer) -> T {
        self.storage_raw().read_from_address(sc_address, key)
    }
}
