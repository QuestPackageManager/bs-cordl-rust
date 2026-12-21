use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+AsyncTaskMethodBuilder_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "AsyncTaskMethodBuilder`1", feature = "System+Runtime+CompilerServices+AsyncTaskMethodBuilder_1")]
    struct AsyncTaskMethodBuilder_1<TResult> {
        fields {
            pub m_coreState: crate::System::Runtime::CompilerServices::AsyncMethodBuilderCore,
            pub m_task: __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>,
        }
        methods {
            inst fn AwaitOnCompleted<TAwaiter, TStateMachine>(awaiter: __il::ByRefMut<TAwaiter>, stateMachine: __il::ByRefMut<TStateMachine>);
            inst fn AwaitUnsafeOnCompleted<TAwaiter, TStateMachine>(awaiter: __il::ByRefMut<TAwaiter>, stateMachine: __il::ByRefMut<TStateMachine>);
            static fn Create() -> crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder_1<TResult>;
            static fn GetTaskForResult(result: TResult) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>;
            inst fn SetException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetResult_TResult0(result: TResult) = "SetResult";
            inst fn SetResult_Task_1_1(completedTask: __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>) = "SetResult";
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
            inst fn Start<TStateMachine>(stateMachine: __il::ByRefMut<TStateMachine>);
            inst fn get_Task() -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>;
        }
    }
}
