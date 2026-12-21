use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+AsyncMethodBuilderCore")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "AsyncMethodBuilderCore", feature = "System+Runtime+CompilerServices+AsyncMethodBuilderCore")]
    struct AsyncMethodBuilderCore {
        fields {
            pub m_stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>,
            pub m_defaultContextAction: __il::Gc<crate::System::Action>,
        }
        types {
            #[cfg(feature = "System+Runtime+CompilerServices+AsyncMethodBuilderCore+ContinuationWrapper")]
            pub ContinuationWrapper = crate::System::Runtime::CompilerServices::AsyncMethodBuilderCore_ContinuationWrapper;
            #[cfg(feature = "System+Runtime+CompilerServices+AsyncMethodBuilderCore+MoveNextRunner")]
            pub MoveNextRunner = crate::System::Runtime::CompilerServices::AsyncMethodBuilderCore_MoveNextRunner;
        }
        methods {
            static fn CreateContinuationWrapper(continuation: __il::Gc<crate::System::Action>, invokeAction: __il::Gc<crate::System::Action>, innerTask: __il::Gc<crate::System::Threading::Tasks::Task>) -> __il::Gc<crate::System::Action>;
            inst fn GetCompletionAction(taskForTracing: __il::Gc<crate::System::Threading::Tasks::Task>, runnerToInitialize: __il::ByRefMut<__il::Gc<crate::System::Runtime::CompilerServices::AsyncMethodBuilderCore_MoveNextRunner>>) -> __il::Gc<crate::System::Action>;
            inst fn OutputAsyncCausalityEvents(innerTask: __il::Gc<crate::System::Threading::Tasks::Task>, continuation: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Action>;
            inst fn PostBoxInitialization(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>, runner: __il::Gc<crate::System::Runtime::CompilerServices::AsyncMethodBuilderCore_MoveNextRunner>, builtTask: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
            static fn ThrowAsync(exception: __il::Gc<crate::System::Exception>, targetContext: __il::Gc<crate::System::Threading::SynchronizationContext>);
            static fn TryGetContinuationTask(action: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+CompilerServices+AsyncMethodBuilderCore+ContinuationWrapper"
)]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "AsyncMethodBuilderCore/ContinuationWrapper", feature = "System+Runtime+CompilerServices+AsyncMethodBuilderCore+ContinuationWrapper")]
    class AsyncMethodBuilderCore_ContinuationWrapper: __il::Il2CppObject {
        fields {
            pub m_continuation: __il::Gc<crate::System::Action>,
            pub m_invokeAction: __il::Gc<crate::System::Action>,
            pub m_innerTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        methods {
            inst fn Invoke();
            ctor fn New(continuation: __il::Gc<crate::System::Action>, invokeAction: __il::Gc<crate::System::Action>, innerTask: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn _ctor(continuation: __il::Gc<crate::System::Action>, invokeAction: __il::Gc<crate::System::Action>, innerTask: __il::Gc<crate::System::Threading::Tasks::Task>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+CompilerServices+AsyncMethodBuilderCore+MoveNextRunner"
)]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "AsyncMethodBuilderCore/MoveNextRunner", feature = "System+Runtime+CompilerServices+AsyncMethodBuilderCore+MoveNextRunner")]
    class AsyncMethodBuilderCore_MoveNextRunner: __il::Il2CppObject {
        fields {
            pub m_context: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub m_stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>,
        }
        methods {
            static fn InvokeMoveNext(stateMachine: __il::Gc<__il::Il2CppObject>);
            ctor fn New(context: __il::Gc<crate::System::Threading::ExecutionContext>, stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
            inst fn Run();
            inst fn _ctor(context: __il::Gc<crate::System::Threading::ExecutionContext>, stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>) = ".ctor";
        }
    }
}
