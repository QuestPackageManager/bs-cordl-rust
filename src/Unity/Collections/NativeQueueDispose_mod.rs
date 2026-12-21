use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeQueueDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeQueueDispose", feature = "Unity+Collections+NativeQueueDispose")]
    struct NativeQueueDispose {
        fields {
            pub m_QueueData: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Dispose();
        }
    }
}
