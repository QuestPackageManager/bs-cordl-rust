use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+TaskAwaiter")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "TaskAwaiter", feature = "System+Runtime+CompilerServices+TaskAwaiter")]
    struct TaskAwaiter {
        implements {
            crate::System::Runtime::CompilerServices::ICriticalNotifyCompletion,
            crate::System::Runtime::CompilerServices::INotifyCompletion,
        }
        fields {
            pub m_task: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        methods {
            inst fn GetResult();
            static fn HandleNonSuccessAndDebuggerNotification(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn OnCompleted(continuation: __il::Gc<crate::System::Action>);
            static fn OnCompletedInternal(task: __il::Gc<crate::System::Threading::Tasks::Task>, continuation: __il::Gc<crate::System::Action>, continueOnCapturedContext: bool, flowExecutionContext: bool);
            static fn OutputWaitEtwEvents(task: __il::Gc<crate::System::Threading::Tasks::Task>, continuation: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Action>;
            static fn ThrowForNonSuccess(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn UnsafeOnCompleted(continuation: __il::Gc<crate::System::Action>);
            static fn ValidateEnd(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn _ctor(task: __il::Gc<crate::System::Threading::Tasks::Task>) = ".ctor";
            inst fn get_IsCompleted() -> bool;
        }
    }
}
