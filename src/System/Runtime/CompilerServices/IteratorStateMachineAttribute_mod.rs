use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+IteratorStateMachineAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "IteratorStateMachineAttribute", feature = "System+Runtime+CompilerServices+IteratorStateMachineAttribute")]
    class IteratorStateMachineAttribute: crate::System::Runtime::CompilerServices::StateMachineAttribute {
        methods {
            ctor fn New(stateMachineType: __il::Gc<crate::System::Type>);
            inst fn _ctor(stateMachineType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
