use crate::contexts::common::{Epoch, PaymentsVec};

multiversx_sc::imports!();
multiversx_sc::derive_imports!();

#[derive(TypeAbi, TopEncode, TopDecode, NestedEncode, NestedDecode, Clone, Copy, Default)]
pub struct LockOption {
    pub lock_epochs: Epoch,
    pub penalty_start_percentage: u64,
}

pub const MAX_LOCK_OPTIONS: usize = 10;
pub type AllLockOptions = ArrayVec<LockOption, MAX_LOCK_OPTIONS>;
static LOCKED_TOKEN_ID_STORAGE_KEY: &[u8] = b"lockedTokenId";

mod locked_token_wrapper_proxy {
    use super::*;

    #[multiversx_sc::proxy]
    pub trait LockedTokenWrapperProxy {
        #[payable("*")]
        #[endpoint(wrapLockedToken)]
        fn wrap_locked_token_endpoint(&self) -> EsdtTokenPayment;

        #[payable("*")]
        #[endpoint(unwrapLockedToken)]
        fn unwrap_locked_token_endpoint(&self) -> EsdtTokenPayment;

        #[view(getWrappedTokenId)]
        fn wrapped_token(&self) -> NonFungibleTokenMapper;
    }
}

mod energy_factory_proxy {
    use super::*;

    #[multiversx_sc::proxy]
    pub trait EnergyFactoryProxy {
        #[payable("*")]
        #[endpoint(lockTokens)]
        fn lock_tokens_endpoint(
            &self,
            lock_epochs: Epoch,
            opt_destination: OptionalValue<ManagedAddress>,
        ) -> EsdtTokenPayment;

        #[payable("*")]
        #[endpoint(mergeTokens)]
        fn merge_tokens_endpoint(
            &self,
            opt_original_caller: OptionalValue<ManagedAddress>,
        ) -> EsdtTokenPayment;

        #[payable("*")]
        #[endpoint(unlockEarly)]
        fn unlock_early(&self) {}
    }
}

#[multiversx_sc::module]
pub trait LockedTokenInteractorModule:
    crate::storage::StorageModule
    + crate::utils::UtilsModule
{
    fn lock_tokens(&self, payment: EsdtTokenPayment, epoch: Epoch) -> EsdtTokenPayment {
        let energy_factory_address = self.energy_factory_address().get();
        self.energy_factory_proxy(energy_factory_address)
            .lock_tokens_endpoint(epoch, OptionalValue::<ManagedAddress>::None)
            .with_esdt_transfer(payment)
            .execute_on_dest_context()
    }

    fn merge_locked_tokens(&self, locked_tokens: PaymentsVec<Self::Api>) -> EsdtTokenPayment {
        if locked_tokens.len() == 1 {
            return locked_tokens.get(0);
        }

        let energy_factory_address = self.energy_factory_address().get();
        self.energy_factory_proxy(energy_factory_address)
            .merge_tokens_endpoint(OptionalValue::<ManagedAddress>::None)
            .with_multi_token_transfer(locked_tokens)
            .execute_on_dest_context()
    }

    fn unlock_xmex_early(&self, payment: EsdtTokenPayment) {
        let energy_factory_address = self.energy_factory_address().get();
        self.energy_factory_proxy(energy_factory_address)
            .unlock_early()
            .with_esdt_transfer(payment)
            .execute_on_dest_context()
    }

    fn wrap_locked_token(&self, payment: EsdtTokenPayment<Self::Api>) -> EsdtTokenPayment {
        let sc_address = self.locked_token_wrapper_sc_address().get();
        self.locked_token_wrapper_proxy(sc_address)
            .wrap_locked_token_endpoint()
            .with_esdt_transfer(payment)
            .execute_on_dest_context()
    }

    fn unwrap_locked_token(&self, payment: EsdtTokenPayment<Self::Api>) -> EsdtTokenPayment {
        let sc_address = self.locked_token_wrapper_sc_address().get();
        self.locked_token_wrapper_proxy(sc_address)
            .unwrap_locked_token_endpoint()
            .with_esdt_transfer(payment)
            .execute_on_dest_context()
    }

    // for read
    fn get_locked_token_id(&self) -> TokenIdentifier {
        let token_id: TokenIdentifier = self.read_raw_storage(
            &self.energy_factory_address().get(),
            ManagedBuffer::new_from_bytes(LOCKED_TOKEN_ID_STORAGE_KEY)
        );
        self.require_valid_token_id(&token_id);
        token_id
    }

    fn get_wrapped_locked_token_id(&self) -> TokenIdentifier {
        let sc_address = self.locked_token_wrapper_sc_address().get();
        let wrapped_locked_token_id: TokenIdentifier = self.locked_token_wrapper_proxy(sc_address)
            .wrapped_token()
            .execute_on_dest_context();
        self.require_valid_token_id(&wrapped_locked_token_id);
        wrapped_locked_token_id
    }

    #[view(getLockOptions)]
    fn get_lock_options(&self) -> AllLockOptions {
        self.read_raw_storage(
            &self.energy_factory_address().get(),
            ManagedBuffer::new_from_bytes(b"lockOptions")
        )
    }

    //
    #[proxy]
    fn locked_token_wrapper_proxy(
        &self,
        sc_address: ManagedAddress,
    ) -> locked_token_wrapper_proxy::Proxy<Self::Api>;

    #[proxy]
    fn energy_factory_proxy(
        &self,
        sc_address: ManagedAddress,
    ) -> energy_factory_proxy::Proxy<Self::Api>;
}
