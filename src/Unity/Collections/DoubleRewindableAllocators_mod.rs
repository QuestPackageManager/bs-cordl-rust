use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+DoubleRewindableAllocators")]
cordl_type! {
    #[il2cpp("Unity.Collections", "DoubleRewindableAllocators", feature = "Unity+Collections+DoubleRewindableAllocators")]
    struct DoubleRewindableAllocators {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub Pointer: __il::Gc<__il::Il2CppObject>,
            pub UpdateAllocatorHelper0: crate::Unity::Collections::AllocatorHelper_1<crate::Unity::Collections::RewindableAllocator>,
            pub UpdateAllocatorHelper1: crate::Unity::Collections::AllocatorHelper_1<crate::Unity::Collections::RewindableAllocator>,
        }
        methods {
            inst fn CheckIsCreated();
            inst fn Dispose();
            inst fn Initialize(backingAllocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, initialSizeInBytes: i32);
            inst fn Update();
            inst fn _ctor(backingAllocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, initialSizeInBytes: i32) = ".ctor";
            inst fn get_Allocator() -> crate::Unity::Collections::RewindableAllocator as __il::ByRefMut<crate::Unity::Collections::RewindableAllocator>;
            inst fn get_EnableBlockFree() -> bool;
            inst fn get_IsCreated() -> bool;
            inst fn set_EnableBlockFree(value: bool);
        }
    }
}
