use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ConfiguredValueTaskAwaitable_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ConfiguredValueTaskAwaitable`1", feature = "System+Runtime+CompilerServices+ConfiguredValueTaskAwaitable_1")]
    struct ConfiguredValueTaskAwaitable_1<TResult> {
        fields {
            pub _value: crate::System::Threading::Tasks::ValueTask_1<TResult>,
        }
        types {
            #[cfg(feature = "System+Runtime+CompilerServices+ConfiguredValueTaskAwaitable_1+ConfiguredValueTaskAwaiter")]
            pub ConfiguredValueTaskAwaiter = crate::System::Runtime::CompilerServices::ConfiguredValueTaskAwaitable_1_ConfiguredValueTaskAwaiter<TResult>;
        }
        methods {
            inst fn GetAwaiter() -> crate::System::Runtime::CompilerServices::ConfiguredValueTaskAwaitable_1_ConfiguredValueTaskAwaiter<TResult>;
            inst fn _ctor(value: crate::System::Threading::Tasks::ValueTask_1<TResult>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+CompilerServices+ConfiguredValueTaskAwaitable_1+ConfiguredValueTaskAwaiter"
)]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ConfiguredValueTaskAwaitable`1/ConfiguredValueTaskAwaiter", feature = "System+Runtime+CompilerServices+ConfiguredValueTaskAwaitable_1+ConfiguredValueTaskAwaiter")]
    struct ConfiguredValueTaskAwaitable_1_ConfiguredValueTaskAwaiter<TResult> {
        implements {
            crate::System::Runtime::CompilerServices::ICriticalNotifyCompletion,
            crate::System::Runtime::CompilerServices::INotifyCompletion,
        }
        fields {
            pub _value: crate::System::Threading::Tasks::ValueTask_1<TResult>,
        }
        methods {
            inst fn GetResult() -> TResult;
            inst fn OnCompleted(continuation: __il::Gc<crate::System::Action>);
            inst fn UnsafeOnCompleted(continuation: __il::Gc<crate::System::Action>);
            inst fn _ctor(value: crate::System::Threading::Tasks::ValueTask_1<TResult>) = ".ctor";
            inst fn get_IsCompleted() -> bool;
        }
    }
}
