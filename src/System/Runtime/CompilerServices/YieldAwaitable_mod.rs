use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+YieldAwaitable")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "YieldAwaitable", feature = "System+Runtime+CompilerServices+YieldAwaitable")]
    struct YieldAwaitable, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "System+Runtime+CompilerServices+YieldAwaitable+YieldAwaiter")]
            pub YieldAwaiter = crate::System::Runtime::CompilerServices::YieldAwaitable_YieldAwaiter;
        }
        methods {
            inst fn GetAwaiter() -> crate::System::Runtime::CompilerServices::YieldAwaitable_YieldAwaiter;
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+YieldAwaitable+YieldAwaiter")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "YieldAwaitable/YieldAwaiter", feature = "System+Runtime+CompilerServices+YieldAwaitable+YieldAwaiter")]
    struct YieldAwaitable_YieldAwaiter, default = zeroed {
        implements {
            crate::System::Runtime::CompilerServices::ICriticalNotifyCompletion,
            crate::System::Runtime::CompilerServices::INotifyCompletion,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn GetResult();
            inst fn OnCompleted(continuation: __il::Gc<crate::System::Action>);
            static fn QueueContinuation(continuation: __il::Gc<crate::System::Action>, flowContext: bool);
            static fn RunAction(state: __il::Gc<__il::Il2CppObject>);
            inst fn UnsafeOnCompleted(continuation: __il::Gc<crate::System::Action>);
            inst fn get_IsCompleted() -> bool;
        }
    }
}
