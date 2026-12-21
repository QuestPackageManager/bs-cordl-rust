use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+UnsafeQueueDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UnsafeQueueDispose", feature = "Unity+Collections+UnsafeQueueDispose")]
    struct UnsafeQueueDispose {
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_QueuePool: __il::Gc<__il::Il2CppObject>,
            pub m_AllocatorLabel: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        methods {
            inst fn Dispose();
        }
    }
}
