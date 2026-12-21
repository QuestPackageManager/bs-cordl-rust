use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+TaskAwaiter_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "TaskAwaiter`1", feature = "System+Runtime+CompilerServices+TaskAwaiter_1")]
    struct TaskAwaiter_1<TResult> {
        implements {
            crate::System::Runtime::CompilerServices::ICriticalNotifyCompletion,
            crate::System::Runtime::CompilerServices::INotifyCompletion,
        }
        fields {
            pub m_task: __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>,
        }
        methods {
            inst fn GetResult() -> TResult;
            inst fn OnCompleted(continuation: __il::Gc<crate::System::Action>);
            inst fn UnsafeOnCompleted(continuation: __il::Gc<crate::System::Action>);
            inst fn _ctor(task: __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>) = ".ctor";
            inst fn get_IsCompleted() -> bool;
        }
    }
}
