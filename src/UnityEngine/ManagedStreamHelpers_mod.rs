use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ManagedStreamHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine", "ManagedStreamHelpers", feature = "UnityEngine+ManagedStreamHelpers")]
    class ManagedStreamHelpers: __il::Il2CppObject {
        methods {
            static fn ManagedStreamLength(stream: __il::Gc<crate::System::IO::Stream>, returnValueAddress: crate::System::IntPtr);
            static fn ManagedStreamRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, stream: __il::Gc<crate::System::IO::Stream>, returnValueAddress: crate::System::IntPtr);
            static fn ManagedStreamSeek(offset: i64, origin: u32, stream: __il::Gc<crate::System::IO::Stream>, returnValueAddress: crate::System::IntPtr);
            static fn ValidateLoadFromStream(stream: __il::Gc<crate::System::IO::Stream>);
        }
    }
}
