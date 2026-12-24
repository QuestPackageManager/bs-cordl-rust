use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ICriticalNotifyCompletion")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ICriticalNotifyCompletion", feature = "System+Runtime+CompilerServices+ICriticalNotifyCompletion")]
    interface ICriticalNotifyCompletion, contract = ICriticalNotifyCompletion_Methods {
        implements {
            crate::System::Runtime::CompilerServices::INotifyCompletion,
        }
        methods {
            virtual(0) fn UnsafeOnCompleted(continuation: __il::Gc<crate::System::Action>);
        }
    }
}
