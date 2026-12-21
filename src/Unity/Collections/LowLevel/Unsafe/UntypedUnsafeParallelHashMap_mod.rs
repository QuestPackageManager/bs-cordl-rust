use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UntypedUnsafeParallelHashMap")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UntypedUnsafeParallelHashMap", feature = "Unity+Collections+LowLevel+Unsafe+UntypedUnsafeParallelHashMap")]
    struct UntypedUnsafeParallelHashMap {
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_AllocatorLabel: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
    }
}
