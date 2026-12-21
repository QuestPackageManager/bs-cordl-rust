use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+MCMDictionary")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "MCMDictionary", feature = "System+Runtime+Remoting+Messaging+MCMDictionary")]
    class MCMDictionary: crate::System::Runtime::Remoting::Messaging::MessageDictionary {
        methods {
            ctor fn New(message: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>);
            inst fn _ctor(message: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>) = ".ctor";
        }
    }
}
