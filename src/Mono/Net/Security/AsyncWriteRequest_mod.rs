use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+AsyncWriteRequest")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "AsyncWriteRequest", feature = "Mono+Net+Security+AsyncWriteRequest")]
    class AsyncWriteRequest: crate::Mono::Net::Security::AsyncReadOrWriteRequest {
        methods {
            ctor fn New(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, sync: bool, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32);
            virtual(4) fn Run(status: crate::Mono::Net::Security::AsyncOperationStatus) -> crate::Mono::Net::Security::AsyncOperationStatus;
            inst fn _ctor(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, sync: bool, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) = ".ctor";
        }
    }
}
