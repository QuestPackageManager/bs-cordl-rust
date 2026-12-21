use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapDataDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMapDataDispose", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapDataDispose")]
    struct UnsafeParallelHashMapDataDispose {
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_AllocatorLabel: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        methods {
            inst fn Dispose();
        }
    }
}
