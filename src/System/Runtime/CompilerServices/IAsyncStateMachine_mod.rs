use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+IAsyncStateMachine")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "IAsyncStateMachine", feature = "System+Runtime+CompilerServices+IAsyncStateMachine")]
    interface IAsyncStateMachine, contract = IAsyncStateMachine_Methods {
        methods {
            virtual(0) fn MoveNext();
            virtual(1) fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
