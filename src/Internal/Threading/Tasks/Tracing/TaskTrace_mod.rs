use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Internal+Threading+Tasks+Tracing+TaskTrace")]
cordl_type! {
    #[il2cpp("Internal.Threading.Tasks.Tracing", "TaskTrace", feature = "Internal+Threading+Tasks+Tracing+TaskTrace")]
    class TaskTrace: __il::Il2CppObject {
        methods {
            static fn TaskScheduled(OriginatingTaskSchedulerID: i32, OriginatingTaskID: i32, TaskID: i32, CreatingTaskID: i32, TaskCreationOptions: i32);
            static fn TaskWaitBegin_Asynchronous(OriginatingTaskSchedulerID: i32, OriginatingTaskID: i32, TaskID: i32);
            static fn TaskWaitBegin_Synchronous(OriginatingTaskSchedulerID: i32, OriginatingTaskID: i32, TaskID: i32);
            static fn TaskWaitEnd(OriginatingTaskSchedulerID: i32, OriginatingTaskID: i32, TaskID: i32);
            static fn get_Enabled() -> bool;
        }
    }
}
