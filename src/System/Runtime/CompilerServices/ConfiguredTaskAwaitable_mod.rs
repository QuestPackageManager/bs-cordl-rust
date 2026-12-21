use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ConfiguredTaskAwaitable")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ConfiguredTaskAwaitable", feature = "System+Runtime+CompilerServices+ConfiguredTaskAwaitable")]
    struct ConfiguredTaskAwaitable {
        fields {
            pub m_configuredTaskAwaiter: crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_ConfiguredTaskAwaiter,
        }
        types {
            #[cfg(feature = "System+Runtime+CompilerServices+ConfiguredTaskAwaitable+ConfiguredTaskAwaiter")]
            pub ConfiguredTaskAwaiter = crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_ConfiguredTaskAwaiter;
        }
        methods {
            inst fn GetAwaiter() -> crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_ConfiguredTaskAwaiter;
            inst fn _ctor(task: __il::Gc<crate::System::Threading::Tasks::Task>, continueOnCapturedContext: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+CompilerServices+ConfiguredTaskAwaitable+ConfiguredTaskAwaiter"
)]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ConfiguredTaskAwaitable/ConfiguredTaskAwaiter", feature = "System+Runtime+CompilerServices+ConfiguredTaskAwaitable+ConfiguredTaskAwaiter")]
    struct ConfiguredTaskAwaitable_ConfiguredTaskAwaiter {
        implements {
            crate::System::Runtime::CompilerServices::ICriticalNotifyCompletion,
            crate::System::Runtime::CompilerServices::INotifyCompletion,
        }
        fields {
            pub m_task: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub m_continueOnCapturedContext: bool,
        }
        methods {
            inst fn GetResult();
            inst fn OnCompleted(continuation: __il::Gc<crate::System::Action>);
            inst fn UnsafeOnCompleted(continuation: __il::Gc<crate::System::Action>);
            inst fn _ctor(task: __il::Gc<crate::System::Threading::Tasks::Task>, continueOnCapturedContext: bool) = ".ctor";
            inst fn get_IsCompleted() -> bool;
        }
    }
}
