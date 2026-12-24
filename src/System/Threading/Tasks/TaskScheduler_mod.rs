use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskScheduler")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskScheduler", feature = "System+Threading+Tasks+TaskScheduler")]
    class TaskScheduler: __il::Il2CppObject, contract = TaskScheduler_Methods {
        fields {
            pub m_taskSchedulerId: i32,
        }
        types {
            #[cfg(feature = "System+Threading+Tasks+TaskScheduler+SystemThreadingTasks_TaskSchedulerDebugView")]
            pub SystemThreadingTasks_TaskSchedulerDebugView = crate::System::Threading::Tasks::TaskScheduler_SystemThreadingTasks_TaskSchedulerDebugView;
        }
        methods {
            ctor fn New();
            virtual(7) fn NotifyWorkItemProgress();
            static fn PublishUnobservedTaskException(sender: __il::Gc<__il::Il2CppObject>, ueea: __il::Gc<crate::System::Threading::Tasks::UnobservedTaskExceptionEventArgs>);
            abstract(4) fn QueueTask(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            virtual(6) fn TryDequeue(task: __il::Gc<crate::System::Threading::Tasks::Task>) -> bool;
            abstract(5) fn TryExecuteTaskInline(task: __il::Gc<crate::System::Threading::Tasks::Task>, taskWasPreviouslyQueued: bool) -> bool;
            inst fn TryRunInline(task: __il::Gc<crate::System::Threading::Tasks::Task>, taskWasPreviouslyQueued: bool) -> bool;
            inst fn _ctor() = ".ctor";
            static fn get_Current() -> __il::Gc<crate::System::Threading::Tasks::TaskScheduler>;
            static fn get_Default() -> __il::Gc<crate::System::Threading::Tasks::TaskScheduler>;
            inst fn get_Id() -> i32;
            static fn get_InternalCurrent() -> __il::Gc<crate::System::Threading::Tasks::TaskScheduler>;
            virtual(8) fn get_RequiresAtomicStartTransition() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Threading+Tasks+TaskScheduler+SystemThreadingTasks_TaskSchedulerDebugView"
)]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskScheduler/SystemThreadingTasks_TaskSchedulerDebugView", feature = "System+Threading+Tasks+TaskScheduler+SystemThreadingTasks_TaskSchedulerDebugView")]
    class TaskScheduler_SystemThreadingTasks_TaskSchedulerDebugView: __il::Il2CppObject {}
}
