use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeStreamBlockData")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeStreamBlockData", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStreamBlockData")]
    struct UnsafeStreamBlockData {
        fields {
            pub Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
            pub Blocks: __il::Gc<__il::Il2CppObject>,
            pub BlockCount: i32,
            pub Ranges: crate::Unity::Collections::AllocatorManager_Block,
            pub RangeCount: i32,
        }
        consts {
            AllocationSize: i32 = 4096i32;
        }
        methods {
            inst fn Allocate(oldBlock: __il::Gc<__il::Il2CppObject>, threadIndex: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn Free(oldBlock: __il::Gc<__il::Il2CppObject>);
        }
    }
}
