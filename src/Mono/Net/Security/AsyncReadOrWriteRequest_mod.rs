use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+AsyncReadOrWriteRequest")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "AsyncReadOrWriteRequest", feature = "Mono+Net+Security+AsyncReadOrWriteRequest")]
    class AsyncReadOrWriteRequest: crate::Mono::Net::Security::AsyncProtocolRequest, contract = AsyncReadOrWriteRequest_Methods {
        fields {
            pub _UserBuffer_k__BackingField: __il::Gc<crate::Mono::Net::Security::BufferOffsetSize>,
            pub _CurrentSize_k__BackingField: i32,
        }
        methods {
            ctor fn New(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, sync: bool, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, sync: bool, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) = ".ctor";
            inst fn get_CurrentSize() -> i32;
            inst fn get_UserBuffer() -> __il::Gc<crate::Mono::Net::Security::BufferOffsetSize>;
            inst fn set_CurrentSize(value: i32);
        }
    }
}
