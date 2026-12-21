use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+AsyncVoidMethodBuilder")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "AsyncVoidMethodBuilder", feature = "System+Runtime+CompilerServices+AsyncVoidMethodBuilder")]
    struct AsyncVoidMethodBuilder {
        fields {
            pub m_synchronizationContext: __il::Gc<crate::System::Threading::SynchronizationContext>,
            pub m_coreState: crate::System::Runtime::CompilerServices::AsyncMethodBuilderCore,
            pub m_task: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        methods {
            inst fn AwaitOnCompleted<TAwaiter, TStateMachine>(awaiter: __il::ByRefMut<TAwaiter>, stateMachine: __il::ByRefMut<TStateMachine>);
            inst fn AwaitUnsafeOnCompleted<TAwaiter, TStateMachine>(awaiter: __il::ByRefMut<TAwaiter>, stateMachine: __il::ByRefMut<TStateMachine>);
            static fn Create() -> crate::System::Runtime::CompilerServices::AsyncVoidMethodBuilder;
            inst fn NotifySynchronizationContextOfCompletion();
            inst fn SetException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetResult();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
            inst fn Start<TStateMachine>(stateMachine: __il::ByRefMut<TStateMachine>);
            inst fn get_Task() -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}
