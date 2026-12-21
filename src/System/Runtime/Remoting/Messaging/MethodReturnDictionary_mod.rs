use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+MethodReturnDictionary")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "MethodReturnDictionary", feature = "System+Runtime+Remoting+Messaging+MethodReturnDictionary")]
    class MethodReturnDictionary: crate::System::Runtime::Remoting::Messaging::MessageDictionary {
        methods {
            ctor fn New(message: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodReturnMessage>);
            inst fn _ctor(message: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodReturnMessage>) = ".ctor";
        }
    }
}
