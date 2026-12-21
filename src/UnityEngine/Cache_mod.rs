use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Cache")]
cordl_type! {
    #[il2cpp("UnityEngine", "Cache", feature = "UnityEngine+Cache")]
    struct Cache {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Cache>,
        }
        fields {
            pub m_Handle: i32,
        }
        methods {
            static fn Cache_GetPath(handle: i32) -> __il::Gc<__il::Il2CppString>;
            static fn Cache_GetPath_Injected(handle: i32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn Cache_IsValid(handle: i32) -> bool;
            static fn Cache_SetExpirationDelay(handle: i32, value: i32);
            static fn Cache_SetMaximumDiskSpaceAvailable(handle: i32, value: i64);
            inst fn Equals_Cache1(other: crate::UnityEngine::Cache) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_handle() -> i32;
            inst fn get_path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_valid() -> bool;
            inst fn set_expirationDelay(value: i32);
            inst fn set_maximumAvailableStorageSpace(value: i64);
        }
    }
}
