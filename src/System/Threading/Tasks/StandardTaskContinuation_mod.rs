use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+StandardTaskContinuation")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "StandardTaskContinuation", feature = "System+Threading+Tasks+StandardTaskContinuation")]
    class StandardTaskContinuation: crate::System::Threading::Tasks::TaskContinuation {
        fields {
            pub m_task: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub m_options: crate::System::Threading::Tasks::TaskContinuationOptions,
            pub m_taskScheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>,
        }
        methods {
            ctor fn New(task: __il::Gc<crate::System::Threading::Tasks::Task>, options: crate::System::Threading::Tasks::TaskContinuationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>);
            virtual(4) fn Run(completedTask: __il::Gc<crate::System::Threading::Tasks::Task>, bCanInlineContinuationTask: bool);
            inst fn _ctor(task: __il::Gc<crate::System::Threading::Tasks::Task>, options: crate::System::Threading::Tasks::TaskContinuationOptions, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) = ".ctor";
        }
    }
}
