use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeScratchAllocator")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeScratchAllocator", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeScratchAllocator")]
    struct UnsafeScratchAllocator {
        fields {
            pub m_Pointer: __il::Gc<__il::Il2CppObject>,
            pub m_LengthInBytes: i32,
            pub m_CapacityInBytes: i32,
        }
        methods {
            inst fn Allocate_i32_0(sizeInBytes: i32, alignmentInBytes: i32) -> __il::Gc<__il::Il2CppObject> = "Allocate";
            inst fn Allocate_i32_1<T>(count: i32) -> __il::Gc<__il::Il2CppObject> = "Allocate";
            inst fn CheckAllocationDoesNotExceedCapacity(requestedSize: u64);
            inst fn _ctor(ptr: __il::Gc<__il::Il2CppObject>, capacityInBytes: i32) = ".ctor";
        }
    }
}
