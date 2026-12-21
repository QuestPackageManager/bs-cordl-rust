use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeRingQueueDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeRingQueueDispose", feature = "Unity+Collections+NativeRingQueueDispose")]
    struct NativeRingQueueDispose {
        fields {
            pub m_QueueData: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Dispose();
        }
    }
}
