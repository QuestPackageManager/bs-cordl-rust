use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeBitArrayUnsafeUtility")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeBitArrayUnsafeUtility", feature = "Unity+Collections+LowLevel+Unsafe+NativeBitArrayUnsafeUtility")]
    class NativeBitArrayUnsafeUtility: __il::Il2CppObject {
        methods {
            static fn ConvertExistingDataToNativeBitArray(ptr: __il::Gc<__il::Il2CppObject>, sizeInBytes: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeBitArray;
        }
    }
}
