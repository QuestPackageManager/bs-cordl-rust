use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+InternalTaskOptions")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "InternalTaskOptions")]
    enum InternalTaskOptions: i32 {
        ContinuationTask = 512i32,
        DoNotDispose = 16384i32,
        InternalOptionsMask = 65280i32,
        LazyCancellation = 4096i32,
        None = 0i32,
        PromiseTask = 1024i32,
        QueuedByRuntime = 8192i32,
    }
}
