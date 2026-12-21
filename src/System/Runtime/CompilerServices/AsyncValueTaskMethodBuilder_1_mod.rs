use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+AsyncValueTaskMethodBuilder_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "AsyncValueTaskMethodBuilder`1", feature = "System+Runtime+CompilerServices+AsyncValueTaskMethodBuilder_1")]
    struct AsyncValueTaskMethodBuilder_1<TResult> {
        fields {
            pub _methodBuilder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder_1<TResult>,
            pub _result: TResult,
            pub _haveResult: bool,
            pub _useBuilder: bool,
        }
        methods {
            inst fn AwaitUnsafeOnCompleted<TAwaiter, TStateMachine>(awaiter: __il::ByRefMut<TAwaiter>, stateMachine: __il::ByRefMut<TStateMachine>);
            static fn Create() -> crate::System::Runtime::CompilerServices::AsyncValueTaskMethodBuilder_1<TResult>;
            inst fn SetException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetResult(result: TResult);
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
            inst fn Start<TStateMachine>(stateMachine: __il::ByRefMut<TStateMachine>);
            inst fn get_Task() -> crate::System::Threading::Tasks::ValueTask_1<TResult>;
        }
    }
}
