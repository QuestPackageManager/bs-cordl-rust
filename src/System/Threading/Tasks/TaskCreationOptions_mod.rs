use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskCreationOptions")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskCreationOptions")]
    enum TaskCreationOptions: i32 {
        AttachedToParent = 4i32,
        DenyChildAttach = 8i32,
        HideScheduler = 16i32,
        LongRunning = 2i32,
        None = 0i32,
        PreferFairness = 1i32,
        RunContinuationsAsynchronously = 64i32,
    }
}
