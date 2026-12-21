use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+UnsafeQueueDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UnsafeQueueDisposeJob", feature = "Unity+Collections+UnsafeQueueDisposeJob")]
    struct UnsafeQueueDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::UnsafeQueueDispose,
        }
        methods {
            inst fn Execute();
        }
    }
}
