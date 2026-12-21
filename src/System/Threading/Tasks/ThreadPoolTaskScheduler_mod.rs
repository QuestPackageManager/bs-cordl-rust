use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+ThreadPoolTaskScheduler")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "ThreadPoolTaskScheduler", feature = "System+Threading+Tasks+ThreadPoolTaskScheduler")]
    class ThreadPoolTaskScheduler: crate::System::Threading::Tasks::TaskScheduler {
        methods {
            ctor fn New();
            virtual(7) fn NotifyWorkItemProgress();
            virtual(4) fn QueueTask(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            virtual(6) fn TryDequeue(task: __il::Gc<crate::System::Threading::Tasks::Task>) -> bool;
            virtual(5) fn TryExecuteTaskInline(task: __il::Gc<crate::System::Threading::Tasks::Task>, taskWasPreviouslyQueued: bool) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_RequiresAtomicStartTransition() -> bool;
        }
    }
}
