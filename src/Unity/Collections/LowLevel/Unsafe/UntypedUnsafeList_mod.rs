use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UntypedUnsafeList")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UntypedUnsafeList", feature = "Unity+Collections+LowLevel+Unsafe+UntypedUnsafeList")]
    struct UntypedUnsafeList {
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub m_length: i32,
            pub m_capacity: i32,
            pub Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
            pub padding: i32,
        }
    }
}
