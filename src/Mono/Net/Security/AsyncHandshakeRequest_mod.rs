use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+AsyncHandshakeRequest")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "AsyncHandshakeRequest", feature = "Mono+Net+Security+AsyncHandshakeRequest")]
    class AsyncHandshakeRequest: crate::Mono::Net::Security::AsyncProtocolRequest {
        methods {
            ctor fn New(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, sync: bool);
            virtual(4) fn Run(status: crate::Mono::Net::Security::AsyncOperationStatus) -> crate::Mono::Net::Security::AsyncOperationStatus;
            inst fn _ctor(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, sync: bool) = ".ctor";
        }
    }
}
