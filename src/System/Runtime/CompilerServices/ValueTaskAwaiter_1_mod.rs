use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ValueTaskAwaiter_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ValueTaskAwaiter`1", feature = "System+Runtime+CompilerServices+ValueTaskAwaiter_1")]
    struct ValueTaskAwaiter_1<TResult> {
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
