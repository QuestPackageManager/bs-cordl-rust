use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ConfiguredValueTaskAwaitable")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ConfiguredValueTaskAwaitable", feature = "System+Runtime+CompilerServices+ConfiguredValueTaskAwaitable")]
    struct ConfiguredValueTaskAwaitable {
        fields {
            pub _value: crate::System::Threading::Tasks::ValueTask,
        }
        types {
            #[cfg(feature = "System+Runtime+CompilerServices+ConfiguredValueTaskAwaitable+ConfiguredValueTaskAwaiter")]
            pub ConfiguredValueTaskAwaiter = crate::System::Runtime::CompilerServices::ConfiguredValueTaskAwaitable_ConfiguredValueTaskAwaiter;
        }
        methods {
            inst fn GetAwaiter() -> crate::System::Runtime::CompilerServices::ConfiguredValueTaskAwaitable_ConfiguredValueTaskAwaiter;
            inst fn _ctor(value: crate::System::Threading::Tasks::ValueTask) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+CompilerServices+ConfiguredValueTaskAwaitable+ConfiguredValueTaskAwaiter"
)]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ConfiguredValueTaskAwaitable/ConfiguredValueTaskAwaiter", feature = "System+Runtime+CompilerServices+ConfiguredValueTaskAwaitable+ConfiguredValueTaskAwaiter")]
    struct ConfiguredValueTaskAwaitable_ConfiguredValueTaskAwaiter {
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
