use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+AsyncTaskMethodBuilder")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "AsyncTaskMethodBuilder", feature = "System+Runtime+CompilerServices+AsyncTaskMethodBuilder")]
    struct AsyncTaskMethodBuilder {
        fields {
            pub m_builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder_1<crate::System::Threading::Tasks::VoidTaskResult>,
        }
        methods {
            inst fn AwaitOnCompleted<TAwaiter, TStateMachine>(awaiter: __il::ByRefMut<TAwaiter>, stateMachine: __il::ByRefMut<TStateMachine>);
            inst fn AwaitUnsafeOnCompleted<TAwaiter, TStateMachine>(awaiter: __il::ByRefMut<TAwaiter>, stateMachine: __il::ByRefMut<TStateMachine>);
            static fn Create() -> crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder;
            inst fn SetException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetResult();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
            inst fn Start<TStateMachine>(stateMachine: __il::ByRefMut<TStateMachine>);
            inst fn get_Task() -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}
