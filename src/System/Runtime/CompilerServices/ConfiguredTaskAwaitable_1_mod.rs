use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ConfiguredTaskAwaitable_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ConfiguredTaskAwaitable`1", feature = "System+Runtime+CompilerServices+ConfiguredTaskAwaitable_1")]
    struct ConfiguredTaskAwaitable_1<TResult> {
        fields {
            pub m_configuredTaskAwaiter: crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_1_ConfiguredTaskAwaiter<TResult>,
        }
        types {
            #[cfg(feature = "System+Runtime+CompilerServices+ConfiguredTaskAwaitable_1+ConfiguredTaskAwaiter")]
            pub ConfiguredTaskAwaiter = crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_1_ConfiguredTaskAwaiter<TResult>;
        }
        methods {
            inst fn GetAwaiter() -> crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_1_ConfiguredTaskAwaiter<TResult>;
            inst fn _ctor(task: __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>, continueOnCapturedContext: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+CompilerServices+ConfiguredTaskAwaitable_1+ConfiguredTaskAwaiter"
)]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ConfiguredTaskAwaitable`1/ConfiguredTaskAwaiter", feature = "System+Runtime+CompilerServices+ConfiguredTaskAwaitable_1+ConfiguredTaskAwaiter")]
    struct ConfiguredTaskAwaitable_1_ConfiguredTaskAwaiter<TResult> {
        implements {
            crate::System::Runtime::CompilerServices::ICriticalNotifyCompletion,
            crate::System::Runtime::CompilerServices::INotifyCompletion,
        }
        fields {
            pub m_task: __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>,
            pub m_continueOnCapturedContext: bool,
        }
        methods {
            inst fn GetResult() -> TResult;
            inst fn OnCompleted(continuation: __il::Gc<crate::System::Action>);
            inst fn UnsafeOnCompleted(continuation: __il::Gc<crate::System::Action>);
            inst fn _ctor(task: __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>, continueOnCapturedContext: bool) = ".ctor";
            inst fn get_IsCompleted() -> bool;
        }
    }
}
