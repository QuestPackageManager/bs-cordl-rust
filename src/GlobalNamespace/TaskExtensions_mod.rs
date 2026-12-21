use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TaskExtensions")]
cordl_type! {
    #[il2cpp("", "TaskExtensions", feature = "TaskExtensions")]
    class TaskExtensions: __il::Il2CppObject {
        methods {
            static fn WaitAsyncInternal_Task0(task: __il::Gc<crate::System::Threading::Tasks::Task>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WaitAsyncInternal";
            static fn WaitAsyncInternal_Task_1_1<T>(task: __il::Gc<crate::System::Threading::Tasks::Task_1<T>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "WaitAsyncInternal";
            static fn WaitAsync_Task0(task: __il::Gc<crate::System::Threading::Tasks::Task>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WaitAsync";
            static fn WaitAsync_Task_1_1<T>(task: __il::Gc<crate::System::Threading::Tasks::Task_1<T>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "WaitAsync";
            static fn WaitWithTimeoutAsync_Task1(task: __il::Gc<crate::System::Threading::Tasks::Task>, timeout: crate::System::TimeSpan, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WaitWithTimeoutAsync";
            static fn WaitWithTimeoutAsync_Task_1_0<T>(task: __il::Gc<crate::System::Threading::Tasks::Task_1<T>>, timeout: crate::System::TimeSpan, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "WaitWithTimeoutAsync";
            static fn WithCancellation<T>(task: __il::Gc<crate::System::Threading::Tasks::Task_1<T>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>>;
        }
    }
}
