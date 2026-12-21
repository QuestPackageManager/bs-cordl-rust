use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskContinuationOptions")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskContinuationOptions")]
    enum TaskContinuationOptions: i32 {
        AttachedToParent = 4i32,
        DenyChildAttach = 8i32,
        ExecuteSynchronously = 524288i32,
        HideScheduler = 16i32,
        LazyCancellation = 32i32,
        LongRunning = 2i32,
        None = 0i32,
        NotOnCanceled = 262144i32,
        NotOnFaulted = 131072i32,
        NotOnRanToCompletion = 65536i32,
        OnlyOnCanceled = 196608i32,
        OnlyOnFaulted = 327680i32,
        OnlyOnRanToCompletion = 393216i32,
        PreferFairness = 1i32,
        RunContinuationsAsynchronously = 64i32,
    }
}
