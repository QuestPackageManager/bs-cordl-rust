use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+AsyncValueTaskMethodBuilder")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "AsyncValueTaskMethodBuilder", feature = "System+Runtime+CompilerServices+AsyncValueTaskMethodBuilder")]
    struct AsyncValueTaskMethodBuilder {
        fields {
            pub _methodBuilder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder,
            pub _haveResult: bool,
            pub _useBuilder: bool,
        }
        methods {
            inst fn AwaitUnsafeOnCompleted<TAwaiter, TStateMachine>(awaiter: __il::ByRefMut<TAwaiter>, stateMachine: __il::ByRefMut<TStateMachine>);
            static fn Create() -> crate::System::Runtime::CompilerServices::AsyncValueTaskMethodBuilder;
            inst fn SetException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetResult();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
            inst fn Start<TStateMachine>(stateMachine: __il::ByRefMut<TStateMachine>);
            inst fn get_Task() -> crate::System::Threading::Tasks::ValueTask;
        }
    }
}
