use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+INotifyCompletion")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "INotifyCompletion", feature = "System+Runtime+CompilerServices+INotifyCompletion")]
    interface INotifyCompletion, contract = INotifyCompletion_Methods {
        methods {
            virtual(0) fn OnCompleted(continuation: __il::Gc<crate::System::Action>);
        }
    }
}
