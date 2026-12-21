use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Internal+Runtime+Augments+TaskTraceCallbacks")]
cordl_type! {
    #[il2cpp("Internal.Runtime.Augments", "TaskTraceCallbacks", feature = "Internal+Runtime+Augments+TaskTraceCallbacks")]
    class TaskTraceCallbacks: __il::Il2CppObject {
        methods {
            virtual(8) fn TaskScheduled(OriginatingTaskSchedulerID: i32, OriginatingTaskID: i32, TaskID: i32, CreatingTaskID: i32, TaskCreationOptions: i32);
            virtual(5) fn TaskWaitBegin_Asynchronous(OriginatingTaskSchedulerID: i32, OriginatingTaskID: i32, TaskID: i32);
            virtual(6) fn TaskWaitBegin_Synchronous(OriginatingTaskSchedulerID: i32, OriginatingTaskID: i32, TaskID: i32);
            virtual(7) fn TaskWaitEnd(OriginatingTaskSchedulerID: i32, OriginatingTaskID: i32, TaskID: i32);
            virtual(4) fn get_Enabled() -> bool;
        }
    }
}
