use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeQueueDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeQueueDisposeJob", feature = "Unity+Collections+NativeQueueDisposeJob")]
    struct NativeQueueDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::NativeQueueDispose,
        }
        methods {
            inst fn Execute();
        }
    }
}
