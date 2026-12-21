use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+MemoryLabel")]
cordl_type! {
    #[il2cpp("Unity.Collections", "MemoryLabel", feature = "Unity+Collections+MemoryLabel")]
    struct MemoryLabel {
        fields {
            pub pointer: crate::System::IntPtr,
            pub allocator: crate::Unity::Collections::Allocator,
        }
        methods {
            static fn IsNullOrEmpty(str: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsNullOrEmpty__Unmanaged(name: __il::Gc<__il::Il2CppObject>, nameLen: i32) -> bool;
            static fn SupportsAllocator(allocator: crate::Unity::Collections::Allocator) -> bool;
            inst fn _ctor(areaName: __il::Gc<__il::Il2CppString>, objectName: __il::Gc<__il::Il2CppString>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn get_IsCreated() -> bool;
        }
    }
}
