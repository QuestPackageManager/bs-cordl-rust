use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+AsyncStateMachineAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "AsyncStateMachineAttribute", feature = "System+Runtime+CompilerServices+AsyncStateMachineAttribute")]
    class AsyncStateMachineAttribute: crate::System::Runtime::CompilerServices::StateMachineAttribute {
        methods {
            ctor fn New(stateMachineType: __il::Gc<crate::System::Type>);
            inst fn _ctor(stateMachineType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
