use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeRingQueueDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeRingQueueDisposeJob", feature = "Unity+Collections+NativeRingQueueDisposeJob")]
    struct NativeRingQueueDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::NativeRingQueueDispose,
        }
        methods {
            inst fn Execute();
        }
    }
}
