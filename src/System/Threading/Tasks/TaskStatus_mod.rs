use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskStatus")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskStatus")]
    enum TaskStatus: i32 {
        Canceled = 6i32,
        Created = 0i32,
        Faulted = 7i32,
        RanToCompletion = 5i32,
        Running = 3i32,
        WaitingForActivation = 1i32,
        WaitingForChildrenToComplete = 4i32,
        WaitingToRun = 2i32,
    }
}
