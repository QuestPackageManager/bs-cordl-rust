use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskSchedulerAwaitTaskContinuation")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskSchedulerAwaitTaskContinuation", feature = "System+Threading+Tasks+TaskSchedulerAwaitTaskContinuation")]
    class TaskSchedulerAwaitTaskContinuation: crate::System::Threading::Tasks::AwaitTaskContinuation {
        fields {
            pub m_scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>,
        }
        methods {
            ctor fn New(scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>, action: __il::Gc<crate::System::Action>, flowExecutionContext: bool);
            inst fn Run(ignored: __il::Gc<crate::System::Threading::Tasks::Task>, canInlineContinuationTask: bool);
            inst fn _ctor(scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>, action: __il::Gc<crate::System::Action>, flowExecutionContext: bool) = ".ctor";
        }
    }
}
