use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ValueTaskAwaiter")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ValueTaskAwaiter", feature = "System+Runtime+CompilerServices+ValueTaskAwaiter")]
    struct ValueTaskAwaiter {
        implements {
            crate::System::Runtime::CompilerServices::ICriticalNotifyCompletion,
            crate::System::Runtime::CompilerServices::INotifyCompletion,
        }
        fields {
            pub _value: crate::System::Threading::Tasks::ValueTask,
        }
        methods {
            inst fn GetResult();
            inst fn OnCompleted(continuation: __il::Gc<crate::System::Action>);
            inst fn UnsafeOnCompleted(continuation: __il::Gc<crate::System::Action>);
            inst fn _ctor(value: crate::System::Threading::Tasks::ValueTask) = ".ctor";
            inst fn get_IsCompleted() -> bool;
        }
    }
}
